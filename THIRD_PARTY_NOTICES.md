# Third-party notices

FilePilot (codinome interno) é distribuído sob Apache-2.0 (ver `LICENSE`).
Este arquivo lista as dependências de software declaradas no SBOM
`docs/governance/fp-gov-003a/evidence/sbom-fp-gov-003a.cdx.json`.

- Gerado por metadados (`Cargo.lock` + `package-lock.json`), em 2026-12-23.
- **Não substitui** os textos de licença originais de cada pacote.
- Antes de distribuir um binário, colete os arquivos LICENSE de cada
  dependência efetivamente distribuída e preserve as linhas de copyright.

Componentes: **497**.

## Obrigações específicas

- **MPL-2.0** (copyleft fraco por arquivo): disponibilizar o texto da
  licença e a fonte dos arquivos MPL usados. As dependências MPL não foram
  modificadas neste projeto. Se forem, a fonte modificada deve ser publicada.
- **Unicode-3.0**: incluir o aviso de licença Unicode nos dados derivados
  (normalização e tabela de case folding).
- **Zlib**: não remover o aviso de origem dos arquivos do componente.
- **r-efi** declara `MIT OR Apache-2.0 OR LGPL-2.1-or-later`: o projeto
  escolhe MIT/Apache-2.0 e não exerce a opção LGPL.
- **Apache-2.0**: o `NOTICE` cobre apenas o trabalho próprio; avisos de
  terceiros devem ser preservados.

## Resumo por licença declarada

| Licença declarada | Componentes |
|---|---:|
| MIT OR Apache-2.0 | 170 |
| MIT | 144 |
| Apache-2.0 OR MIT | 47 |
| Apache-2.0 | 30 |
| MPL-2.0 | 19 |
| Unicode-3.0 | 18 |
| Zlib OR Apache-2.0 OR MIT | 16 |
| MIT/Apache-2.0 | 13 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 5 |
| Unlicense OR MIT | 4 |
| BSD-3-Clause | 3 |
| Apache-2.0/MIT | 3 |
| CC0-1.0 OR MIT-0 OR Apache-2.0 | 2 |
| Zlib | 2 |
| ISC | 2 |
| MIT OR Zlib OR Apache-2.0 | 2 |
| BSD-3-Clause OR MIT OR Apache-2.0 | 2 |
| MIT OR Apache-2.0 OR LGPL-2.1-or-later | 2 |
| MIT OR Apache-2.0 OR Zlib | 2 |
| Unlicense/MIT | 2 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | 2 |
| 0BSD OR MIT OR Apache-2.0 | 1 |
| CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception | 1 |
| BSD-3-Clause AND MIT | 1 |
| BSD-3-Clause/MIT | 1 |
| Apache-2.0 AND MIT | 1 |
| Apache-2.0 / MIT | 1 |
| Apache-2.0 WITH LLVM-exception | 1 |

## Componentes

| Ecossistema | Componente | Versão | Licença declarada |
|---|---|---|---|
| cargo | adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| cargo | aho-corasick | 1.1.5 | Unlicense OR MIT |
| cargo | alloc-no-stdlib | 3.0.0 | BSD-3-Clause |
| cargo | alloc-stdlib | 0.3.0 | BSD-3-Clause |
| cargo | anyhow | 1.0.105 | MIT OR Apache-2.0 |
| cargo | arrayvec | 0.7.9 | MIT OR Apache-2.0 |
| cargo | async-channel | 2.5.0 | Apache-2.0 OR MIT |
| cargo | atk | 0.19.0 | MIT |
| cargo | atk-sys | 0.19.0 | MIT |
| cargo | atomic-waker | 1.1.2 | Apache-2.0 OR MIT |
| cargo | autocfg | 1.5.2 | Apache-2.0 OR MIT |
| cargo | base64 | 0.21.7 | MIT OR Apache-2.0 |
| cargo | base64 | 0.23.1 | MIT OR Apache-2.0 |
| cargo | bit-set | 0.11.1 | Apache-2.0 OR MIT |
| cargo | bit-vec | 0.10.2 | Apache-2.0 OR MIT |
| cargo | bitflags | 2.13.2 | MIT OR Apache-2.0 |
| cargo | blake3 | 1.8.9 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception |
| cargo | block-buffer | 0.12.3 | MIT OR Apache-2.0 |
| cargo | block2 | 0.6.2 | MIT |
| cargo | brotli | 9.1.6 | BSD-3-Clause AND MIT |
| cargo | brotli-decompressor | 6.4.2 | BSD-3-Clause/MIT |
| cargo | bumpalo | 3.20.4 | MIT OR Apache-2.0 |
| cargo | byteorder | 1.5.1 | Unlicense OR MIT |
| cargo | bytes | 1.12.2 | MIT |
| cargo | cairo-rs | 0.22.11 | MIT |
| cargo | cairo-sys-rs | 0.22.9 | MIT |
| cargo | camino | 1.2.6 | MIT OR Apache-2.0 |
| cargo | cargo-platform | 0.3.3 | MIT OR Apache-2.0 |
| cargo | cargo_metadata | 0.23.1 | MIT |
| cargo | cargo_toml | 1.0.1 | Apache-2.0 OR MIT |
| cargo | cc | 1.15.0 | MIT OR Apache-2.0 |
| cargo | cesu8 | 1.1.0 | Apache-2.0/MIT |
| cargo | cfb | 0.14.0 | MIT |
| cargo | cfg-expr | 0.20.11 | MIT OR Apache-2.0 |
| cargo | cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| cargo | combine | 4.6.10 | MIT |
| cargo | concurrent-queue | 2.5.0 | Apache-2.0 OR MIT |
| cargo | const-oid | 0.10.3 | Apache-2.0 OR MIT |
| cargo | constant_time_eq | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| cargo | cookie | 0.18.4 | MIT OR Apache-2.0 |
| cargo | core-foundation | 0.10.1 | MIT OR Apache-2.0 |
| cargo | core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 |
| cargo | core-graphics | 0.25.0 | MIT OR Apache-2.0 |
| cargo | core-graphics-types | 0.2.0 | MIT OR Apache-2.0 |
| cargo | cpufeatures | 0.3.2 | MIT OR Apache-2.0 |
| cargo | crc32fast | 1.5.6 | MIT OR Apache-2.0 |
| cargo | crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 |
| cargo | crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 |
| cargo | crypto-common | 0.2.2 | MIT OR Apache-2.0 |
| cargo | cssparser | 0.38.0 | MPL-2.0 |
| cargo | cssparser-macros | 0.7.1 | MPL-2.0 |
| cargo | ctor | 1.0.15 | Apache-2.0 OR MIT |
| cargo | darling | 0.24.1 | MIT |
| cargo | darling_core | 0.24.1 | MIT |
| cargo | darling_macro | 0.24.1 | MIT |
| cargo | dbus | 0.9.12 | Apache-2.0/MIT |
| cargo | deranged | 0.5.9 | MIT OR Apache-2.0 |
| cargo | derive_more | 2.1.1 | MIT |
| cargo | derive_more-impl | 2.1.1 | MIT |
| cargo | digest | 0.11.3 | MIT OR Apache-2.0 |
| cargo | dirs | 7.0.0 | MIT OR Apache-2.0 |
| cargo | dirs-sys | 0.5.0 | MIT OR Apache-2.0 |
| cargo | dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT |
| cargo | displaydoc | 0.2.7 | MIT OR Apache-2.0 |
| cargo | dlopen2 | 0.8.2 | MIT |
| cargo | dlopen2_derive | 0.4.3 | MIT |
| cargo | dom_query | 0.30.1 | MIT |
| cargo | dpi | 0.1.2 | Apache-2.0 AND MIT |
| cargo | dtoa | 1.0.11 | MIT OR Apache-2.0 |
| cargo | dtoa-short | 0.3.5 | MPL-2.0 |
| cargo | dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| cargo | dyn-clone | 1.0.20 | MIT OR Apache-2.0 |
| cargo | embed-resource | 3.0.12 | MIT |
| cargo | embed_plist | 1.2.2 | MIT OR Apache-2.0 |
| cargo | equivalent | 1.0.3 | Apache-2.0 OR MIT |
| cargo | erased-serde | 0.4.12 | MIT OR Apache-2.0 |
| cargo | errno | 0.3.15 | MIT OR Apache-2.0 |
| cargo | event-listener | 5.4.2 | Apache-2.0 OR MIT |
| cargo | event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT |
| cargo | fallible-iterator | 0.3.0 | MIT/Apache-2.0 |
| cargo | fallible-streaming-iterator | 0.1.9 | MIT/Apache-2.0 |
| cargo | fastrand | 2.5.0 | Apache-2.0 OR MIT |
| cargo | fdeflate | 0.3.7 | MIT OR Apache-2.0 |
| cargo | field-offset | 0.3.7 | MIT OR Apache-2.0 |
| cargo | find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 |
| cargo | flate2 | 1.1.11 | MIT OR Apache-2.0 |
| cargo | fnv | 1.0.7 | Apache-2.0 / MIT |
| cargo | foldhash | 0.2.0 | Zlib |
| cargo | foreign-types | 0.5.0 | MIT/Apache-2.0 |
| cargo | foreign-types-macros | 0.2.4 | MIT/Apache-2.0 |
| cargo | foreign-types-shared | 0.3.1 | MIT/Apache-2.0 |
| cargo | form_urlencoded | 1.2.3 | MIT OR Apache-2.0 |
| cargo | futures-channel | 0.3.34 | MIT OR Apache-2.0 |
| cargo | futures-core | 0.3.34 | MIT OR Apache-2.0 |
| cargo | futures-executor | 0.3.34 | MIT OR Apache-2.0 |
| cargo | futures-io | 0.3.34 | MIT OR Apache-2.0 |
| cargo | futures-macro | 0.3.34 | MIT OR Apache-2.0 |
| cargo | futures-sink | 0.3.34 | MIT OR Apache-2.0 |
| cargo | futures-task | 0.3.34 | MIT OR Apache-2.0 |
| cargo | futures-util | 0.3.34 | MIT OR Apache-2.0 |
| cargo | gdk | 0.19.0 | MIT |
| cargo | gdk-pixbuf | 0.22.11 | MIT |
| cargo | gdk-pixbuf-sys | 0.22.9 | MIT |
| cargo | gdk-sys | 0.19.0 | MIT |
| cargo | gdkwayland-sys | 0.19.0 | MIT |
| cargo | gdkx11 | 0.19.0 | MIT |
| cargo | gdkx11-sys | 0.19.0 | MIT |
| cargo | getrandom | 0.3.4 | MIT OR Apache-2.0 |
| cargo | getrandom | 0.4.4 | MIT OR Apache-2.0 |
| cargo | gio | 0.22.11 | MIT |
| cargo | gio-sys | 0.22.11 | MIT |
| cargo | glib | 0.22.11 | MIT |
| cargo | glib-macros | 0.22.11 | MIT |
| cargo | glib-sys | 0.22.11 | MIT |
| cargo | glob | 0.3.4 | MIT OR Apache-2.0 |
| cargo | gobject-sys | 0.22.9 | MIT |
| cargo | gtk | 0.19.0 | MIT |
| cargo | gtk-sys | 0.19.0 | MIT |
| cargo | gtk3-macros | 0.19.0 | MIT |
| cargo | hashbrown | 0.17.2 | MIT OR Apache-2.0 |
| cargo | hashlink | 0.12.3 | MIT OR Apache-2.0 |
| cargo | heck | 0.5.0 | MIT OR Apache-2.0 |
| cargo | html5ever | 0.40.1 | MIT OR Apache-2.0 |
| cargo | http | 1.6.0 | MIT OR Apache-2.0 |
| cargo | http-body | 1.1.0 | MIT |
| cargo | http-body-util | 0.1.5 | MIT |
| cargo | httparse | 1.10.1 | MIT OR Apache-2.0 |
| cargo | hybrid-array | 0.4.16 | MIT OR Apache-2.0 |
| cargo | hyper | 1.13.1 | MIT |
| cargo | hyper-util | 0.1.22 | MIT |
| cargo | ico | 0.6.0 | MIT |
| cargo | icu_collections | 2.4.0 | Unicode-3.0 |
| cargo | icu_locale_core | 2.4.0 | Unicode-3.0 |
| cargo | icu_normalizer | 2.4.0 | Unicode-3.0 |
| cargo | icu_normalizer_data | 2.4.0 | Unicode-3.0 |
| cargo | icu_properties | 2.4.0 | Unicode-3.0 |
| cargo | icu_properties_data | 2.4.0 | Unicode-3.0 |
| cargo | icu_provider | 2.4.0 | Unicode-3.0 |
| cargo | ident_case | 1.0.1 | MIT/Apache-2.0 |
| cargo | idna | 1.1.0 | MIT OR Apache-2.0 |
| cargo | idna_adapter | 1.2.2 | Apache-2.0 OR MIT |
| cargo | indexmap | 2.15.0 | Apache-2.0 OR MIT |
| cargo | infer | 0.22.0 | MIT |
| cargo | ipnet | 2.12.3 | MIT OR Apache-2.0 |
| cargo | itoa | 1.0.19 | MIT OR Apache-2.0 |
| cargo | javascriptcore-rs | 2.1.0 | MIT |
| cargo | javascriptcore-rs-sys | 2.1.0 | MIT |
| cargo | jni | 0.21.1 | MIT/Apache-2.0 |
| cargo | jni-sys | 0.3.1 | MIT OR Apache-2.0 |
| cargo | jni-sys | 0.4.1 | MIT OR Apache-2.0 |
| cargo | jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 |
| cargo | js-sys | 0.3.107 | MIT OR Apache-2.0 |
| cargo | json-patch | 5.0.0 | MIT/Apache-2.0 |
| cargo | jsonptr | 0.8.2 | MIT OR Apache-2.0 |
| cargo | keyboard-types | 0.8.3 | MIT OR Apache-2.0 |
| cargo | libappindicator | 0.10.0 | Apache-2.0 OR MIT |
| cargo | libappindicator-sys | 0.10.0 | Apache-2.0 OR MIT |
| cargo | libc | 0.2.192 | MIT OR Apache-2.0 |
| cargo | libdbus-sys | 0.2.7 | Apache-2.0/MIT |
| cargo | libloading | 0.9.1 | ISC |
| cargo | libredox | 0.1.25 | MIT |
| cargo | libsqlite3-sys | 0.41.0 | MIT |
| cargo | link-section | 0.19.5 | Apache-2.0 OR MIT |
| cargo | linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | litemap | 0.8.3 | Unicode-3.0 |
| cargo | lock_api | 0.4.14 | MIT OR Apache-2.0 |
| cargo | log | 0.4.35 | MIT OR Apache-2.0 |
| cargo | markup5ever | 0.40.0 | MIT OR Apache-2.0 |
| cargo | memchr | 2.8.4 | Unlicense OR MIT |
| cargo | memoffset | 0.9.1 | MIT |
| cargo | mime | 0.3.18 | MIT OR Apache-2.0 |
| cargo | miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| cargo | miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| cargo | mio | 1.2.6 | MIT |
| cargo | muda | 0.22.3 | Apache-2.0 OR MIT |
| cargo | ndk | 0.9.0 | MIT OR Apache-2.0 |
| cargo | ndk-context | 0.1.1 | MIT OR Apache-2.0 |
| cargo | ndk-sys | 0.6.0+11769913 | MIT OR Apache-2.0 |
| cargo | new_debug_unreachable | 1.0.6 | MIT |
| cargo | num-conv | 0.2.2 | MIT OR Apache-2.0 |
| cargo | num_enum | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| cargo | num_enum_derive | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| cargo | objc2 | 0.6.5 | MIT |
| cargo | objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-cloud-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-data | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-image | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-location | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-text | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-encode | 4.1.0 | MIT |
| cargo | objc2-exception-helper | 0.1.1 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-foundation | 0.3.2 | MIT |
| cargo | objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-quartz-core | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-ui-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-user-notifications | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-web-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | once_cell | 1.21.4 | MIT OR Apache-2.0 |
| cargo | option-ext | 0.2.0 | MPL-2.0 |
| cargo | pango | 0.22.9 | MIT |
| cargo | pango-sys | 0.22.11 | MIT |
| cargo | parking | 2.2.1 | Apache-2.0 OR MIT |
| cargo | parking_lot | 0.12.5 | MIT OR Apache-2.0 |
| cargo | parking_lot_core | 0.9.12 | MIT OR Apache-2.0 |
| cargo | percent-encoding | 2.3.2 | MIT OR Apache-2.0 |
| cargo | phf | 0.14.0 | MIT |
| cargo | phf_codegen | 0.14.0 | MIT |
| cargo | phf_generator | 0.14.0 | MIT |
| cargo | phf_macros | 0.14.0 | MIT |
| cargo | phf_shared | 0.14.0 | MIT |
| cargo | pin-project-lite | 0.2.19 | Apache-2.0 OR MIT |
| cargo | pkg-config | 0.3.34 | MIT OR Apache-2.0 |
| cargo | plist | 1.11.0 | MIT |
| cargo | png | 0.18.1 | MIT OR Apache-2.0 |
| cargo | potential_utf | 0.1.6 | Unicode-3.0 |
| cargo | powerfmt | 0.2.1 | MIT OR Apache-2.0 |
| cargo | precomputed-hash | 0.1.1 | MIT |
| cargo | proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 |
| cargo | proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| cargo | quick-xml | 0.42.0 | MIT |
| cargo | quote | 1.0.47 | MIT OR Apache-2.0 |
| cargo | r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| cargo | r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| cargo | raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib |
| cargo | redox_syscall | 0.5.18 | MIT |
| cargo | redox_users | 0.5.3 | MIT |
| cargo | regex | 1.13.2 | MIT OR Apache-2.0 |
| cargo | regex-automata | 0.4.19 | MIT OR Apache-2.0 |
| cargo | regex-syntax | 0.8.12 | MIT OR Apache-2.0 |
| cargo | reqwest | 0.13.5 | MIT OR Apache-2.0 |
| cargo | rsqlite-vfs | 0.2.0 | MIT |
| cargo | rusqlite | 0.44.0 | MIT |
| cargo | rustc-hash | 2.1.5 | Apache-2.0 OR MIT |
| cargo | rustc_version | 0.4.1 | MIT OR Apache-2.0 |
| cargo | rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | rustversion | 1.0.23 | MIT OR Apache-2.0 |
| cargo | same-file | 1.0.6 | Unlicense/MIT |
| cargo | schemars | 0.8.22 | MIT |
| cargo | schemars_derive | 0.8.22 | MIT |
| cargo | scopeguard | 1.2.0 | MIT OR Apache-2.0 |
| cargo | selectors | 0.41.0 | MPL-2.0 |
| cargo | semver | 1.0.28 | MIT OR Apache-2.0 |
| cargo | serde | 1.0.230 | MIT OR Apache-2.0 |
| cargo | serde-untagged | 0.1.9 | MIT OR Apache-2.0 |
| cargo | serde_core | 1.0.230 | MIT OR Apache-2.0 |
| cargo | serde_derive | 1.0.230 | MIT OR Apache-2.0 |
| cargo | serde_derive_internals | 0.29.1 | MIT OR Apache-2.0 |
| cargo | serde_json | 1.0.157 | MIT OR Apache-2.0 |
| cargo | serde_repr | 0.1.21 | MIT OR Apache-2.0 |
| cargo | serde_spanned | 1.1.3 | MIT OR Apache-2.0 |
| cargo | serde_with | 3.25.0 | MIT OR Apache-2.0 |
| cargo | serde_with_macros | 3.25.0 | MIT OR Apache-2.0 |
| cargo | serialize-to-javascript | 0.1.2 | MIT OR Apache-2.0 |
| cargo | serialize-to-javascript-impl | 0.1.2 | MIT OR Apache-2.0 |
| cargo | servo_arc | 0.5.0 | MIT OR Apache-2.0 |
| cargo | sha2 | 0.11.3 | MIT OR Apache-2.0 |
| cargo | shlex | 2.0.1 | MIT OR Apache-2.0 |
| cargo | simd-adler32 | 0.3.10 | MIT |
| cargo | siphasher | 1.0.5 | MIT OR Apache-2.0 |
| cargo | slab | 0.4.12 | MIT |
| cargo | smallvec | 1.16.7 | MIT OR Apache-2.0 |
| cargo | socket2 | 0.6.7 | MIT OR Apache-2.0 |
| cargo | soup3 | 0.9.0 | MIT |
| cargo | soup3-sys | 0.9.0 | MIT |
| cargo | sqlite-wasm-rs | 0.7.1 | MIT |
| cargo | stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 |
| cargo | static_vcruntime | 3.0.0 | MIT OR Apache-2.0 OR Zlib |
| cargo | string_cache | 0.11.0 | MIT OR Apache-2.0 |
| cargo | string_cache_codegen | 0.11.2 | MIT OR Apache-2.0 |
| cargo | strsim | 0.11.1 | MIT |
| cargo | swift-rs | 1.0.9 | MIT OR Apache-2.0 |
| cargo | syn | 2.0.119 | MIT OR Apache-2.0 |
| cargo | syn | 3.0.10 | MIT OR Apache-2.0 |
| cargo | sync_wrapper | 1.0.3 | Apache-2.0 |
| cargo | synstructure | 0.14.0 | MIT |
| cargo | system-deps | 7.0.8 | MIT OR Apache-2.0 |
| cargo | system-deps | 9.0.1 | MIT OR Apache-2.0 |
| cargo | tao | 0.38.0 | Apache-2.0 |
| cargo | tao-macros | 0.1.4 | MIT OR Apache-2.0 |
| cargo | target-lexicon | 0.13.5 | Apache-2.0 WITH LLVM-exception |
| cargo | tauri | 2.13.1 | Apache-2.0 OR MIT |
| cargo | tauri-build | 2.8.1 | Apache-2.0 OR MIT |
| cargo | tauri-codegen | 2.8.1 | Apache-2.0 OR MIT |
| cargo | tauri-macros | 2.8.1 | Apache-2.0 OR MIT |
| cargo | tauri-runtime | 2.13.1 | Apache-2.0 OR MIT |
| cargo | tauri-runtime-wry | 2.14.0 | Apache-2.0 OR MIT |
| cargo | tauri-utils | 2.11.1 | Apache-2.0 OR MIT |
| cargo | tauri-winres | 0.3.7 | MIT |
| cargo | tempfile | 3.27.0 | MIT OR Apache-2.0 |
| cargo | tendril | 0.5.1 | MIT OR Apache-2.0 |
| cargo | thiserror | 1.0.69 | MIT OR Apache-2.0 |
| cargo | thiserror | 2.0.21 | MIT OR Apache-2.0 |
| cargo | thiserror-impl | 1.0.69 | MIT OR Apache-2.0 |
| cargo | thiserror-impl | 2.0.21 | MIT OR Apache-2.0 |
| cargo | time | 0.3.55 | MIT OR Apache-2.0 |
| cargo | time-core | 0.1.9 | MIT OR Apache-2.0 |
| cargo | time-macros | 0.2.32 | MIT OR Apache-2.0 |
| cargo | tinystr | 0.8.5 | Unicode-3.0 |
| cargo | tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT |
| cargo | tokio | 1.55.0 | MIT |
| cargo | tokio-util | 0.7.20 | MIT |
| cargo | toml | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| cargo | toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| cargo | toml_edit | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 |
| cargo | toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| cargo | toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| cargo | tower | 0.5.3 | MIT |
| cargo | tower-http | 0.6.11 | MIT |
| cargo | tower-layer | 0.3.3 | MIT |
| cargo | tower-service | 0.3.3 | MIT |
| cargo | tracing | 0.1.45 | MIT |
| cargo | tracing-core | 0.1.37 | MIT |
| cargo | tray-icon | 0.27.0 | MIT OR Apache-2.0 |
| cargo | try-lock | 0.2.5 | MIT |
| cargo | typeid | 1.0.3 | MIT OR Apache-2.0 |
| cargo | typenum | 1.20.1 | MIT OR Apache-2.0 |
| cargo | unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| cargo | unicode-normalization | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| cargo | unicode-segmentation | 1.14.0 | MIT OR Apache-2.0 |
| cargo | url | 2.5.9 | MIT OR Apache-2.0 |
| cargo | urlpattern | 0.6.0 | MIT |
| cargo | utf8_iter | 1.1.0 | Apache-2.0 OR MIT |
| cargo | utf_types | 1.0.0 | Apache-2.0 OR MIT |
| cargo | uuid | 1.29.3 | Apache-2.0 OR MIT |
| cargo | vcpkg | 0.2.15 | MIT/Apache-2.0 |
| cargo | version-compare | 0.2.2 | MIT |
| cargo | version_check | 0.9.5 | MIT/Apache-2.0 |
| cargo | vswhom | 0.1.0 | MIT |
| cargo | vswhom-sys | 0.1.3 | MIT |
| cargo | walkdir | 2.5.1 | Unlicense/MIT |
| cargo | want | 0.3.2 | MIT |
| cargo | wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | wasip2 | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 |
| cargo | wasm-bindgen-futures | 0.4.80 | MIT OR Apache-2.0 |
| cargo | wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 |
| cargo | wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 |
| cargo | wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 |
| cargo | wasm-streams | 0.5.0 | MIT OR Apache-2.0 |
| cargo | web-sys | 0.3.107 | MIT OR Apache-2.0 |
| cargo | web-time | 1.1.0 | MIT OR Apache-2.0 |
| cargo | web_atoms | 0.3.0 | MIT OR Apache-2.0 |
| cargo | webkit2gtk | 3.1.0 | MIT |
| cargo | webkit2gtk-sys | 3.1.0 | MIT |
| cargo | webview2-com | 0.39.1 | MIT |
| cargo | webview2-com-macros | 0.8.1 | MIT |
| cargo | webview2-com-sys | 0.39.1 | MIT |
| cargo | winapi | 0.3.9 | MIT/Apache-2.0 |
| cargo | winapi-i686-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 |
| cargo | winapi-util | 0.1.11 | Unlicense OR MIT |
| cargo | winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 |
| cargo | window-vibrancy | 0.8.1 | Apache-2.0 OR MIT |
| cargo | windows | 0.62.2 | MIT OR Apache-2.0 |
| cargo | windows-collections | 0.3.2 | MIT OR Apache-2.0 |
| cargo | windows-core | 0.62.2 | MIT OR Apache-2.0 |
| cargo | windows-future | 0.3.2 | MIT OR Apache-2.0 |
| cargo | windows-implement | 0.60.2 | MIT OR Apache-2.0 |
| cargo | windows-interface | 0.59.3 | MIT OR Apache-2.0 |
| cargo | windows-link | 0.101.0 | MIT OR Apache-2.0 |
| cargo | windows-link | 0.2.1 | MIT OR Apache-2.0 |
| cargo | windows-numerics | 0.3.1 | MIT OR Apache-2.0 |
| cargo | windows-result | 0.4.1 | MIT OR Apache-2.0 |
| cargo | windows-strings | 0.5.1 | MIT OR Apache-2.0 |
| cargo | windows-sys | 0.101.0 | MIT OR Apache-2.0 |
| cargo | windows-sys | 0.45.0 | MIT OR Apache-2.0 |
| cargo | windows-sys | 0.61.2 | MIT OR Apache-2.0 |
| cargo | windows-targets | 0.42.2 | MIT OR Apache-2.0 |
| cargo | windows-threading | 0.2.1 | MIT OR Apache-2.0 |
| cargo | windows-version | 0.1.7 | MIT OR Apache-2.0 |
| cargo | windows_aarch64_gnullvm | 0.42.2 | MIT OR Apache-2.0 |
| cargo | windows_aarch64_msvc | 0.42.2 | MIT OR Apache-2.0 |
| cargo | windows_i686_gnu | 0.42.2 | MIT OR Apache-2.0 |
| cargo | windows_i686_msvc | 0.42.2 | MIT OR Apache-2.0 |
| cargo | windows_x86_64_gnu | 0.42.2 | MIT OR Apache-2.0 |
| cargo | windows_x86_64_gnullvm | 0.42.2 | MIT OR Apache-2.0 |
| cargo | windows_x86_64_msvc | 0.42.2 | MIT OR Apache-2.0 |
| cargo | winnow | 1.0.5 | MIT |
| cargo | winreg | 0.56.0 | MIT |
| cargo | wit-bindgen | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | writeable | 0.6.4 | Unicode-3.0 |
| cargo | wry | 0.58.2 | Apache-2.0 OR MIT |
| cargo | x11 | 2.21.0 | MIT |
| cargo | x11-dl | 2.21.0 | MIT |
| cargo | yoke | 0.8.4 | Unicode-3.0 |
| cargo | yoke-derive | 0.8.4 | Unicode-3.0 |
| cargo | zerofrom | 0.1.8 | Unicode-3.0 |
| cargo | zerofrom-derive | 0.1.8 | Unicode-3.0 |
| cargo | zerotrie | 0.2.5 | Unicode-3.0 |
| cargo | zerovec | 0.11.9 | Unicode-3.0 |
| cargo | zerovec-derive | 0.11.7 | Unicode-3.0 |
| cargo | zlib-rs | 0.6.10 | Zlib |
| cargo | zmij | 1.0.23 | MIT |
| npm | @axe-core/playwright | 4.14.1 | MPL-2.0 |
| npm | @jridgewell/gen-mapping | 0.3.13 | MIT |
| npm | @jridgewell/remapping | 2.3.5 | MIT |
| npm | @jridgewell/resolve-uri | 3.1.3 | MIT |
| npm | @jridgewell/sourcemap-codec | 1.6.0 | MIT |
| npm | @jridgewell/trace-mapping | 0.3.31 | MIT |
| npm | @oxc-project/types | 0.163.0 | MIT |
| npm | @playwright/test | 1.66.1 | Apache-2.0 |
| npm | @rolldown/binding-android-arm-eabi | 1.5.1 | MIT |
| npm | @rolldown/binding-android-arm64 | 1.5.1 | MIT |
| npm | @rolldown/binding-darwin-arm64 | 1.5.1 | MIT |
| npm | @rolldown/binding-darwin-x64 | 1.5.1 | MIT |
| npm | @rolldown/binding-freebsd-x64 | 1.5.1 | MIT |
| npm | @rolldown/binding-linux-arm-gnueabihf | 1.5.1 | MIT |
| npm | @rolldown/binding-linux-arm64-gnu | 1.5.1 | MIT |
| npm | @rolldown/binding-linux-arm64-musl | 1.5.1 | MIT |
| npm | @rolldown/binding-linux-ppc64-gnu | 1.5.1 | MIT |
| npm | @rolldown/binding-linux-s390x-gnu | 1.5.1 | MIT |
| npm | @rolldown/binding-linux-x64-gnu | 1.5.1 | MIT |
| npm | @rolldown/binding-linux-x64-musl | 1.5.1 | MIT |
| npm | @rolldown/binding-openharmony-arm64 | 1.5.1 | MIT |
| npm | @rolldown/binding-wasm32-wasi | 1.5.1 | MIT |
| npm | @rolldown/binding-win32-arm64-msvc | 1.5.1 | MIT |
| npm | @rolldown/binding-win32-x64-msvc | 1.5.1 | MIT |
| npm | @rolldown/pluginutils | 1.1.2 | MIT |
| npm | @sveltejs/acorn-typescript | 1.0.13 | MIT |
| npm | @sveltejs/vite-plugin-svelte | 7.4.0 | MIT |
| npm | @tauri-apps/api | 2.13.0 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-darwin-arm64 | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-darwin-x64 | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-arm-gnueabihf | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-arm64-gnu | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-arm64-musl | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-riscv64-gnu | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-x64-gnu | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-x64-musl | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-win32-arm64-msvc | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-win32-ia32-msvc | 2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-win32-x64-msvc | 2.13.1 | Apache-2.0 OR MIT |
| npm | @types/estree | 1.0.11 | MIT |
| npm | @typescript/typescript-aix-ppc64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-android-arm64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-darwin-arm64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-darwin-x64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-freebsd-arm64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-freebsd-x64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-linux-arm | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-linux-arm64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-linux-loong64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-linux-mips64el | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-linux-ppc64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-linux-riscv64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-linux-s390x | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-linux-x64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-netbsd-arm64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-netbsd-x64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-openbsd-arm64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-openbsd-x64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-sunos-x64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-win32-arm64 | 7.1.2 | Apache-2.0 |
| npm | @typescript/typescript-win32-x64 | 7.1.2 | Apache-2.0 |
| npm | acorn | 8.19.2 | MIT |
| npm | aria-query | 5.3.1 | Apache-2.0 |
| npm | axe-core | 4.14.1 | MPL-2.0 |
| npm | axobject-query | 4.1.0 | Apache-2.0 |
| npm | detect-libc | 2.1.2 | Apache-2.0 |
| npm | devalue | 6.0.4 | MIT |
| npm | esm-env | 1.2.2 | MIT |
| npm | esrap | 2.4.2 | MIT |
| npm | fdir | 6.5.0 | MIT |
| npm | fsevents | 2.3.3 | MIT |
| npm | is-reference | 3.0.3 | MIT |
| npm | lightningcss | 1.33.0 | MPL-2.0 |
| npm | lightningcss-android-arm64 | 1.33.0 | MPL-2.0 |
| npm | lightningcss-darwin-arm64 | 1.33.0 | MPL-2.0 |
| npm | lightningcss-darwin-x64 | 1.33.0 | MPL-2.0 |
| npm | lightningcss-freebsd-x64 | 1.33.0 | MPL-2.0 |
| npm | lightningcss-linux-arm-gnueabihf | 1.33.0 | MPL-2.0 |
| npm | lightningcss-linux-arm64-gnu | 1.33.0 | MPL-2.0 |
| npm | lightningcss-linux-arm64-musl | 1.33.0 | MPL-2.0 |
| npm | lightningcss-linux-x64-gnu | 1.33.0 | MPL-2.0 |
| npm | lightningcss-linux-x64-musl | 1.33.0 | MPL-2.0 |
| npm | lightningcss-win32-arm64-msvc | 1.33.0 | MPL-2.0 |
| npm | lightningcss-win32-x64-msvc | 1.33.0 | MPL-2.0 |
| npm | locate-character | 3.0.0 | MIT |
| npm | magic-string | 0.30.21 | MIT |
| npm | nanoid | 3.3.20 | MIT |
| npm | napi-windows-process-start-time | 0.1.0 | MIT |
| npm | obug | 3.0.0 | MIT |
| npm | picocolors | 1.1.1 | ISC |
| npm | picomatch | 4.0.7 | MIT |
| npm | playwright | 1.66.1 | Apache-2.0 |
| npm | playwright-core | 1.66.1 | Apache-2.0 |
| npm | postcss | 8.5.35 | MIT |
| npm | rolldown | 1.5.1 | MIT |
| npm | source-map-js | 1.3.0 | BSD-3-Clause |
| npm | svelte | 5.63.0 | MIT |
| npm | tinyglobby | 0.2.17 | MIT |
| npm | typescript | 7.1.2 | Apache-2.0 |
| npm | vite | 8.4.5 | MIT |
| npm | vitefu | 1.1.4 | MIT |
| npm | zimmerframe | 1.1.5 | MIT |

## Limitações conhecidas

1. Licenças são as declaradas nos metadados, não conferidas arquivo a arquivo.
2. Não há coleta automática de copyright por pacote.
3. O SBOM inclui dependências de desenvolvimento npm marcadas como excluídas do runtime.
4. Este arquivo não é parecer jurídico.
