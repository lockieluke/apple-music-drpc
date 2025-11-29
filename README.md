# apple-music-drpc

<img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white">

A modern, high-performance Discord RPC Client for Apple Music on macOS, inspired by [apple-music-discord-rpc](https://github.com/NextFire/apple-music-discord-rpc/tree/main).  Written in Rust.

<img src="./assets/ss.png">

<img src="./assets/memory_usage.png">


## Installation

Install with [eget](https://github.com/zyedidia/eget)
```sh
sudo eget --to /usr/local/bin lockieluke/apple-music-drpc
```

### Run at Login

1. Open **System Settings** → **General** → **Login Items**
2. Click the **+** button under "Open at Login"
3. Navigate to `/usr/local/bin/apple-music-drpc` and add it

Alternatively, create a Launch Agent:
```sh
cat > ~/Library/LaunchAgents/com.apple-music-drpc.plist << EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.apple-music-drpc</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/local/bin/apple-music-drpc</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
</dict>
</plist>
EOF
launchctl load ~/Library/LaunchAgents/com.apple-music-drpc.plist
```
