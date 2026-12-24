//! Reading a `.safetensors` file: eight bytes of header length, a JSON header that
//! names each tensor's type, shape and byte range, then the bytes.

use crate::json::Json;
use std::collections::HashMap;

pub struct Tensor {
    pub shape: Vec<usize>,
    pub data: Vec<f32>,
}

pub struct SafeTensors {
    pub tensors: HashMap<String, Tensor>,
}

impl SafeTensors {
    /// Reads the file, converting every tensor to `f32` (the types it knows: F32, F16, BF16).
    pub fn load(path: &str) -> Result<SafeTensors, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        if bytes.len() < 8 {
            return Err(format!("{path}: too short"));
        }
        let n = u64::from_le_bytes(bytes[..8].try_into().unwrap()) as usize;
        let header = bytes.get(8..8 + n).ok_or("header runs past the end of the file")?;
        let header = Json::parse(std::str::from_utf8(header).map_err(|e| e.to_string())?)?;
        let body = &bytes[8 + n..];
        let mut tensors = HashMap::new();
        for (name, info) in header.as_obj().ok_or("header is not an object")? {
            if name == "__metadata__" {
                continue;
            }
            let dtype = info.get("dtype").and_then(Json::as_str).ok_or(format!("{name}: no dtype"))?;
            let shape: Vec<usize> = info
                .get("shape")
                .and_then(Json::as_arr)
                .ok_or(format!("{name}: no shape"))?
                .iter()
                .map(|d| d.as_f64().unwrap_or(0.0) as usize)
                .collect();
            let range = info.get("data_offsets").and_then(Json::as_arr).ok_or(format!("{name}: no data_offsets"))?;
            let (lo, hi) = (range[0].as_f64().unwrap_or(0.0) as usize, range[1].as_f64().unwrap_or(0.0) as usize);
            let raw = body.get(lo..hi).ok_or(format!("{name}: data runs past the end of the file"))?;
            let data: Vec<f32> = match dtype {
                "F32" => raw.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect(),
                "F16" => raw.chunks_exact(2).map(|b| half_to_f32(u16::from_le_bytes([b[0], b[1]]))).collect(),
                "BF16" => raw.chunks_exact(2).map(|b| f32::from_bits((u16::from_le_bytes([b[0], b[1]]) as u32) << 16)).collect(),
                other => return Err(format!("{name}: type {other} is not supported")),
            };
            let count: usize = shape.iter().product();
            if data.len() != count {
                return Err(format!("{name}: {} values for shape {shape:?}", data.len()));
            }
            tensors.insert(name.clone(), Tensor { shape, data });
        }
        Ok(SafeTensors { tensors })
    }

    /// The named tensor's values, checking its shape.
    pub fn take(&mut self, name: &str, shape: &[usize]) -> Result<Vec<f32>, String> {
        let t = self.tensors.remove(name).ok_or(format!("the file has no tensor `{name}`"))?;
        if t.shape != shape {
            return Err(format!("`{name}` has shape {:?}, not {shape:?}", t.shape));
        }
        Ok(t.data)
    }
}

pub fn half_to_f32(h: u16) -> f32 {
    let (s, e, m) = ((h >> 15) as u32, ((h >> 10) & 31) as i32, (h & 1023) as u32);
    let mag = match e {
        0 => m as f32 * 2f32.powi(-24),
        31 => {
            if m == 0 {
                f32::INFINITY
            } else {
                f32::NAN
            }
        }
        _ => (1.0 + m as f32 / 1024.0) * 2f32.powi(e - 15),
    };
    if s == 1 { -mag } else { mag }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_f32_f16_and_bf16() {
        let header = r#"{"__metadata__":{"format":"pt"},"a":{"dtype":"F32","shape":[2],"data_offsets":[0,8]},"b":{"dtype":"F16","shape":[2],"data_offsets":[8,12]},"c":{"dtype":"BF16","shape":[1],"data_offsets":[12,14]}}"#;
        let mut file = (header.len() as u64).to_le_bytes().to_vec();
        file.extend(header.as_bytes());
        file.extend(1.5f32.to_le_bytes());
        file.extend((-2.0f32).to_le_bytes());
        file.extend(0x3c00u16.to_le_bytes()); // 1.0
        file.extend(0xc000u16.to_le_bytes()); // -2.0
        file.extend(0x3f80u16.to_le_bytes()); // 1.0 (bf16)
        let path = std::env::temp_dir().join(format!("distilbert-st-{}.safetensors", std::process::id()));
        std::fs::write(&path, &file).unwrap();
        let mut st = SafeTensors::load(path.to_str().unwrap()).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(st.take("a", &[2]).unwrap(), [1.5, -2.0]);
        assert_eq!(st.take("b", &[2]).unwrap(), [1.0, -2.0]);
        assert_eq!(st.take("c", &[1]).unwrap(), [1.0]);
        assert!(st.take("a", &[2]).is_err()); // taken
    }
}
