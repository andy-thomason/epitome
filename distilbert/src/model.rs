//! DistilBERT for sequence classification: embeddings, six transformer layers, and the
//! classifier on the first token. Dropout is off (inference).

use crate::ops::{gelu, layer_norm, linear, softmax};
use crate::safetensors::SafeTensors;

pub struct Config {
    pub dim: usize,
    pub hidden: usize,
    pub heads: usize,
    pub layers: usize,
    pub vocab: usize,
    pub positions: usize,
    pub labels: usize,
    pub eps: f32,
}

impl Config {
    /// `distilbert-base-uncased` and its fine-tunes: the sizes in their `config.json`.
    pub fn distilbert_base(labels: usize) -> Config {
        Config { dim: 768, hidden: 3072, heads: 12, layers: 6, vocab: 30522, positions: 512, labels, eps: 1e-12 }
    }
}

pub struct Lin {
    pub w: Vec<f32>,
    pub b: Vec<f32>,
}

pub struct Norm {
    pub g: Vec<f32>,
    pub b: Vec<f32>,
}

pub struct Layer {
    pub q: Lin,
    pub k: Lin,
    pub v: Lin,
    pub out: Lin,
    pub sa_norm: Norm,
    pub lin1: Lin,
    pub lin2: Lin,
    pub out_norm: Norm,
}

pub struct Model {
    pub cfg: Config,
    pub words: Vec<f32>,
    pub positions: Vec<f32>,
    pub emb_norm: Norm,
    pub layers: Vec<Layer>,
    pub pre_classifier: Lin,
    pub classifier: Lin,
}

/// What a forward pass leaves.
pub struct Output {
    /// The hidden states: after the embeddings, then after each layer (`n × dim` each).
    pub hidden: Vec<Vec<f32>>,
    pub logits: Vec<f32>,
}

impl Model {
    pub fn load(path: &str, cfg: Config) -> Result<Model, String> {
        let mut st = SafeTensors::load(path)?;
        let (d, h) = (cfg.dim, cfg.hidden);
        let lin = |st: &mut SafeTensors, name: &str, o: usize, i: usize| -> Result<Lin, String> {
            Ok(Lin { w: st.take(&format!("{name}.weight"), &[o, i])?, b: st.take(&format!("{name}.bias"), &[o])? })
        };
        let norm = |st: &mut SafeTensors, name: &str| -> Result<Norm, String> {
            Ok(Norm { g: st.take(&format!("{name}.weight"), &[d])?, b: st.take(&format!("{name}.bias"), &[d])? })
        };
        let words = st.take("distilbert.embeddings.word_embeddings.weight", &[cfg.vocab, d])?;
        let positions = st.take("distilbert.embeddings.position_embeddings.weight", &[cfg.positions, d])?;
        let emb_norm = norm(&mut st, "distilbert.embeddings.LayerNorm")?;
        let mut layers = Vec::new();
        for l in 0..cfg.layers {
            let p = format!("distilbert.transformer.layer.{l}");
            layers.push(Layer {
                q: lin(&mut st, &format!("{p}.attention.q_lin"), d, d)?,
                k: lin(&mut st, &format!("{p}.attention.k_lin"), d, d)?,
                v: lin(&mut st, &format!("{p}.attention.v_lin"), d, d)?,
                out: lin(&mut st, &format!("{p}.attention.out_lin"), d, d)?,
                sa_norm: norm(&mut st, &format!("{p}.sa_layer_norm"))?,
                lin1: lin(&mut st, &format!("{p}.ffn.lin1"), h, d)?,
                lin2: lin(&mut st, &format!("{p}.ffn.lin2"), d, h)?,
                out_norm: norm(&mut st, &format!("{p}.output_layer_norm"))?,
            });
        }
        let pre_classifier = lin(&mut st, "pre_classifier", d, d)?;
        let classifier = lin(&mut st, "classifier", cfg.labels, d)?;
        Ok(Model { cfg, words, positions, emb_norm, layers, pre_classifier, classifier })
    }

    /// Runs the ids through the network.
    pub fn forward(&self, ids: &[u32]) -> Result<Output, String> {
        let (n, d) = (ids.len(), self.cfg.dim);
        if n == 0 || n > self.cfg.positions {
            return Err(format!("{n} tokens: the model takes 1 to {}", self.cfg.positions));
        }
        // Word and position embeddings, summed, then normalised.
        let mut x = vec![0f32; n * d];
        for (p, &id) in ids.iter().enumerate() {
            let id = id as usize;
            if id >= self.cfg.vocab {
                return Err(format!("token id {id} is outside the vocabulary"));
            }
            for i in 0..d {
                x[p * d + i] = self.words[id * d + i] + self.positions[p * d + i];
            }
        }
        x = layer_norm(&x, n, d, &self.emb_norm.g, &self.emb_norm.b, self.cfg.eps);
        let mut hidden = vec![x.clone()];
        for layer in &self.layers {
            x = self.layer(layer, &x, n);
            hidden.push(x.clone());
        }
        // The classifier reads the first token: a linear layer, ReLU, a linear layer.
        let first = &x[..d];
        let mut pre = linear(first, 1, d, &self.pre_classifier.w, &self.pre_classifier.b, d);
        for v in pre.iter_mut() {
            *v = v.max(0.0);
        }
        let logits = linear(&pre, 1, d, &self.classifier.w, &self.classifier.b, self.cfg.labels);
        Ok(Output { hidden, logits })
    }

    fn layer(&self, l: &Layer, x: &[f32], n: usize) -> Vec<f32> {
        let (d, h) = (self.cfg.dim, self.cfg.heads);
        let dh = d / h;
        let q = linear(x, n, d, &l.q.w, &l.q.b, d);
        let k = linear(x, n, d, &l.k.w, &l.k.b, d);
        let v = linear(x, n, d, &l.v.w, &l.v.b, d);
        // Attention, a head at a time: softmax(q kᵀ / √dh) v. (One sequence, no padding,
        // so there is no mask.)
        let scale = 1.0 / (dh as f32).sqrt();
        let mut ctx = vec![0f32; n * d];
        let mut scores = vec![0f32; n];
        for head in 0..h {
            let off = head * dh;
            for i in 0..n {
                for j in 0..n {
                    let mut s = 0f32;
                    for c in 0..dh {
                        s += q[i * d + off + c] * scale * k[j * d + off + c];
                    }
                    scores[j] = s;
                }
                softmax(&mut scores);
                for c in 0..dh {
                    let mut s = 0f32;
                    for j in 0..n {
                        s += scores[j] * v[j * d + off + c];
                    }
                    ctx[i * d + off + c] = s;
                }
            }
        }
        let attn = linear(&ctx, n, d, &l.out.w, &l.out.b, d);
        let mut sa: Vec<f32> = attn.iter().zip(x).map(|(a, b)| a + b).collect();
        sa = layer_norm(&sa, n, d, &l.sa_norm.g, &l.sa_norm.b, self.cfg.eps);
        // The feed-forward network: expand, GELU, contract; add the input; normalise.
        let mut f = linear(&sa, n, d, &l.lin1.w, &l.lin1.b, self.cfg.hidden);
        for v in f.iter_mut() {
            *v = gelu(*v);
        }
        let f = linear(&f, n, self.cfg.hidden, &l.lin2.w, &l.lin2.b, d);
        let out: Vec<f32> = f.iter().zip(&sa).map(|(a, b)| a + b).collect();
        layer_norm(&out, n, d, &l.out_norm.g, &l.out_norm.b, self.cfg.eps)
    }
}

/// Probabilities from logits.
pub fn probabilities(logits: &[f32]) -> Vec<f32> {
    let mut p = logits.to_vec();
    softmax(&mut p);
    p
}
