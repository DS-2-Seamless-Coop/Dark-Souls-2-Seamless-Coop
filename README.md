# Dark-Souls-2-Seamless-Coop
Dark-Souls-2-Seamless-Coop: Rust session configurator and SOTFS 1.03 x64 companion for six-player seamless co-op, isolated save slots, bonfire sync, and Intel CPU tuning.
a# Dark-Souls-2-Seamless-Coop — SOTFS 1.03 x64 Co-op Suite

<img width="2200" height="1100" alt="images1" src="https://github.com/user-attachments/assets/e45e8216-2393-4257-996c-723eaae2d59f" />

**Dark Souls 2 Seamless Coop** (Yui public alpha for **Scholar of the First Sin 1.03 x64**) removes fog-wall barriers and session disconnects so up to **6 players** can traverse Drangleic together with synchronized bonfires and separate `.co2` saves.
<img width="739" height="415" alt="images2" src="https://github.com/user-attachments/assets/3fa8b651-e7de-4bcd-a3c0-6f7cec6929cf" />

## Six-Player SOTFS 1.03 Co-op Sessions Without Fog Walls

Keep your vanilla save files untouched while customizing enemy scaling, friendly-fire rules, and session passphrases cleanly in one INI file.

- **Separate Save Extension**: Isolates seamless co-op progression away from standard matchmaking saves.
- **Up to 6 Connected Peers**: Shared boss progress, synchronized bonfire rests, and seamless zone transitions.
- **Intel Performance Fix**: Addresses frame-time stalls reported on hybrid P-core / E-core desktop CPUs.

<img width="640" height="360" alt="images3" src="https://github.com/user-attachments/assets/a4d8377a-46e4-4436-8ff2-793722a108b6" />
<img width="2200" height="1100" alt="images4" src="https://github.com/user-attachments/assets/5759b558-477a-4438-8d35-f621dd10ed07" />
<img width="596" height="335" alt="images5" src="https://github.com/user-attachments/assets/cf5a32e2-bf18-471f-b2d1-f5f38aeffb06" />

## Rust Session Config Generator and Save Isolation

Compile the bundled **Rust** CLI (`files/src/`) to generate validated `ds2sc_settings.ini` files and check save slot paths.

<img width="739" height="415" alt="images6" src="https://github.com/user-attachments/assets/98d058c4-7f97-49cd-8eb6-f9e9ac251b9f" />
<img width="385" height="216" alt="images7" src="https://github.com/user-attachments/assets/77e4b423-f9d1-472b-9ef5-3d11a77c5129" />

### Build with Cargo

```bash
cargo build --release
./target/release/ds2sc-cfg --players 6 --password drangleic --hp-scale 50
```
<img width="1300" height="372" alt="images8" src="https://github.com/user-attachments/assets/2bf3394d-359e-4f9d-b5d6-cf3d0f32a2aa" />
