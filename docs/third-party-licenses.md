# Third-party license review

## Scope and reproducibility

This is an inventory and preliminary engineering review, not a legal opinion or a completed distribution notice bundle. It covers Cargo normal and build dependency edges for `x86_64-unknown-linux-gnu`, using the checked-in lockfile and current default features. Build tools are included even when they are not shipped. Different targets, feature sets, build environments, source distributions, or container images require a separate review. The inventory does not establish which components are present in any particular final artifact.

Cargo.lock SHA-256: `12ae7ccc2bd2db90a691ebcd1ee8bb66936e0fe9345580b964f53979a0f21d60`.

Reproduce with `cargo metadata --locked --format-version 1 --filter-platform x86_64-unknown-linux-gnu` and `cargo tree --locked --target x86_64-unknown-linux-gnu --edges normal,build`. Crate metadata provides license expressions, not a substitute for reviewing the included license files and embedded third-party materials. Slash-separated expressions below are reproduced from package metadata and require interpretation against the published package.

## Distribution requirements to verify

- Include the project Apache-2.0 license. For Apache-licensed components, provide the license and preserve applicable copyright, attribution, modification and NOTICE requirements; inspect each upstream package for a NOTICE file.
- For MIT, BSD and zlib components, preserve the relevant copyright and permission or disclaimer text as required by each actual license, including when distributed as binaries.
- Unicode-3.0 terms apply where indicated, including the combined expression on unicode-ident. Retain the applicable copyright and permission notice according to the license and distribution form.
- `matchit` declares `MIT AND BSD-3-Clause`: review and preserve both `LICENSE` and `LICENSE.httprouter`; selecting just one is insufficient.
- Dual-license expressions containing `OR` permit a choice only as specified by the upstream terms; document the choice for each distributed component. Do not treat `AND` as a choice.
- `libsqlite3-sys` 0.30.1 is MIT-licensed; its `bundled` feature is enabled. The bundled SQLite source contains a public-domain dedication. Review the SQLite source and any additional bundled content separately rather than assuming the wrapper license covers it.
- Inventory dependency license texts, copyright notices, and any embedded or nested third-party components for the exact artifact. Package all required materials with binaries and images, and review base images, operating-system packages, OpenSSH and other bundled tools once chosen.

No root NOTICE file was found in a scan of package roots and nested directories up to four levels deep. This is not proof that no attribution exists elsewhere; review included license texts, source headers and embedded components. A preliminary collection of upstream license files is available in [third-party-licenses](../third-party-licenses/README.md); it is not a validated distribution notice bundle. Linux binaries and Docker images are intended distribution formats; no container base image has been selected.

## Inventory

| Crate | Version | Declared license | License/notice files found in package |
| --- | --- | --- | --- |
| allocator-api2 | 0.2.22 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| atoi | 2.0.0 | `MIT` | `LICENSE` |
| atomic-waker | 1.1.2 | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-THIRD-PARTY` |
| autocfg | 1.5.1 | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` |
| axum | 0.8.9 | `MIT` | `LICENSE` |
| axum-core | 0.5.6 | `MIT` | `LICENSE` |
| base64 | 0.22.1 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| block-buffer | 0.10.4 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| bytes | 1.12.2 | `MIT` | `LICENSE` |
| cc | 1.13.0 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| cfg-if | 1.0.5 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| cpufeatures | 0.2.17 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| crc | 3.4.0 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| crc-catalog | 2.5.0 | `MIT OR Apache-2.0` | `LICENSES/Apache-2.0.txt`, `LICENSES/MIT.txt` |
| crossbeam-queue | 0.3.14 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| crossbeam-utils | 0.8.23 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| crypto-common | 0.1.7 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| digest | 0.10.7 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| displaydoc | 0.2.7 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| dotenvy | 0.15.7 | `MIT` | `LICENSE` |
| either | 1.19.0 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| equivalent | 1.0.3 | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` |
| event-listener | 5.4.2 | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` |
| find-msvc-tools | 0.1.17 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| flume | 0.11.1 | `Apache-2.0/MIT` | `LICENSE-APACHE`, `LICENSE-MIT` |
| foldhash | 0.1.5 | `Zlib` | `LICENSE` |
| form_urlencoded | 1.2.3 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| futures-channel | 0.3.34 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| futures-core | 0.3.34 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| futures-executor | 0.3.34 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| futures-intrusive | 0.5.0 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| futures-io | 0.3.34 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| futures-sink | 0.3.34 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| futures-task | 0.3.34 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| futures-util | 0.3.34 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| generic-array | 0.14.7 | `MIT` | `LICENSE` |
| hashbrown | 0.15.5 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| hashbrown | 0.17.2 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| hashlink | 0.10.0 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| heck | 0.5.0 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| hex | 0.4.3 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| http | 1.6.0 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| http-body | 1.1.0 | `MIT` | `LICENSE` |
| http-body-util | 0.1.5 | `MIT` | `LICENSE` |
| httparse | 1.10.1 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| httpdate | 1.0.3 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| hyper | 1.13.1 | `MIT` | `LICENSE` |
| hyper-util | 0.1.21 | `MIT` | `LICENSE` |
| icu_collections | 2.4.0 | `Unicode-3.0` | `LICENSE` |
| icu_locale_core | 2.4.0 | `Unicode-3.0` | `LICENSE` |
| icu_normalizer | 2.4.0 | `Unicode-3.0` | `LICENSE` |
| icu_normalizer_data | 2.4.0 | `Unicode-3.0` | `LICENSE` |
| icu_properties | 2.4.0 | `Unicode-3.0` | `LICENSE` |
| icu_properties_data | 2.4.0 | `Unicode-3.0` | `LICENSE` |
| icu_provider | 2.4.0 | `Unicode-3.0` | `LICENSE` |
| idna | 1.1.0 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| idna_adapter | 1.2.2 | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` |
| indexmap | 2.14.2 | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` |
| itoa | 1.0.19 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| libc | 0.2.191 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| libsqlite3-sys | 0.30.1 | `MIT` | `LICENSE`, `sqlcipher/LICENSE` |
| litemap | 0.8.3 | `Unicode-3.0` | `LICENSE` |
| lock_api | 0.4.14 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| log | 0.4.35 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| matchit | 0.8.4 | `MIT AND BSD-3-Clause` | `LICENSE`, `LICENSE.httprouter` |
| memchr | 2.8.4 | `Unlicense OR MIT` | `COPYING`, `LICENSE-MIT` |
| mime | 0.3.18 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| mio | 1.2.5 | `MIT` | `LICENSE` |
| num-traits | 0.2.19 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| once_cell | 1.21.4 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| parking | 2.2.1 | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-THIRD-PARTY` |
| parking_lot | 0.12.5 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| parking_lot_core | 0.9.12 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| percent-encoding | 2.3.2 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| pin-project-lite | 0.2.19 | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` |
| pkg-config | 0.3.34 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| potential_utf | 0.1.6 | `Unicode-3.0` | `LICENSE` |
| proc-macro2 | 1.0.107 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| quote | 1.0.47 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| ryu | 1.0.23 | `Apache-2.0 OR BSL-1.0` | `LICENSE-APACHE`, `LICENSE-BOOST` |
| scopeguard | 1.2.0 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| serde | 1.0.229 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| serde_core | 1.0.229 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| serde_derive | 1.0.229 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| serde_json | 1.0.157 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| serde_urlencoded | 0.7.1 | `MIT/Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| sha2 | 0.10.9 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| shlex | 2.0.1 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| slab | 0.4.12 | `MIT` | `LICENSE` |
| smallvec | 1.16.6 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| socket2 | 0.6.5 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| spin | 0.9.9 | `MIT` | `LICENSE` |
| sqlx | 0.8.6 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| sqlx-core | 0.8.6 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| sqlx-macros | 0.8.6 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| sqlx-macros-core | 0.8.6 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| sqlx-sqlite | 0.8.6 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| stable_deref_trait | 1.2.1 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| syn | 2.0.119 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| syn | 3.0.10 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| sync_wrapper | 1.0.3 | `Apache-2.0` | `LICENSE` |
| synstructure | 0.14.0 | `MIT` | `LICENSE` |
| thiserror | 2.0.21 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| thiserror-impl | 2.0.21 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| tinystr | 0.8.5 | `Unicode-3.0` | `LICENSE` |
| tokio | 1.54.1 | `MIT` | `LICENSE` |
| tokio-macros | 2.7.2 | `MIT` | `LICENSE` |
| tokio-stream | 0.1.19 | `MIT` | `LICENSE` |
| tower | 0.5.3 | `MIT` | `LICENSE` |
| tower-layer | 0.3.3 | `MIT` | `LICENSE` |
| tower-service | 0.3.3 | `MIT` | `LICENSE` |
| tracing | 0.1.44 | `MIT` | `LICENSE` |
| tracing-attributes | 0.1.31 | `MIT` | `LICENSE` |
| tracing-core | 0.1.36 | `MIT` | `LICENSE` |
| typenum | 1.20.1 | `MIT OR Apache-2.0` | `LICENSE`, `LICENSE-APACHE`, `LICENSE-MIT` |
| unicode-ident | 1.0.27 | `(MIT OR Apache-2.0) AND Unicode-3.0` | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-UNICODE` |
| url | 2.5.9 | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| utf8_iter | 1.1.0 | `Apache-2.0 OR MIT` | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` |
| utf_types | 1.0.0 | `Apache-2.0 OR MIT` | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` |
| vcpkg | 0.2.15 | `MIT/Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| version_check | 0.9.5 | `MIT/Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` |
| writeable | 0.6.4 | `Unicode-3.0` | `LICENSE` |
| yoke | 0.8.4 | `Unicode-3.0` | `LICENSE` |
| yoke-derive | 0.8.4 | `Unicode-3.0` | `LICENSE` |
| zerofrom | 0.1.8 | `Unicode-3.0` | `LICENSE` |
| zerofrom-derive | 0.1.8 | `Unicode-3.0` | `LICENSE` |
| zerotrie | 0.2.5 | `Unicode-3.0` | `LICENSE` |
| zerovec | 0.11.9 | `Unicode-3.0` | `LICENSE` |
| zerovec-derive | 0.11.7 | `Unicode-3.0` | `LICENSE` |
| zmij | 1.0.23 | `MIT` | `LICENSE-MIT` |
