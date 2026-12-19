## Proxmox client

GNOME native app for managing your Proxmox VE server from your linux desktop
This project is written in rust by hand only using GTK bindings and proxmox_client crate

> This project is currently in development, if something is not working or missing report it in issues tab

Current progress : 
| Feature | State |
|-----------|-----------|
| UI   | 🚧 In Progress |
| Proxmox connection | 🚧 In Progress  |
| Settings persistance   | 📝 To do |

To build, install rust :
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
Then clone and build the project :
```bash
git clone https://github.com/esteladac/ProxmoxClient/
cd ProxmoxClient
cargo build --release
```

Then the built binary is "target/ProxmoxClient"
In the future the project will be packed in a flatpak and available from GNOME software and flathub

