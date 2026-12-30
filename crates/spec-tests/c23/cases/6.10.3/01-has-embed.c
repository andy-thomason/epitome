// clause: 6.10.3
// expect: run
// gcc: no: gcc 13 has no #embed or __has_embed
// 6.10.3 (C23): __has_embed gives __STDC_EMBED_FOUND__, __STDC_EMBED_EMPTY__
// or __STDC_EMBED_NOT_FOUND__ (1, 2, 0 here).
#if __has_embed("data.bin") != __STDC_EMBED_FOUND__
#error found
#endif
#if __has_embed("empty.bin") != __STDC_EMBED_EMPTY__
#error empty
#endif
#if __has_embed("no_such_resource.bin") != __STDC_EMBED_NOT_FOUND__
#error not found
#endif
#if __STDC_EMBED_NOT_FOUND__ != 0 || __STDC_EMBED_FOUND__ != 1 || __STDC_EMBED_EMPTY__ != 2
#error values
#endif
int main(void) { return 0; }
