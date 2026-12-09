# adminctl

start, stop or restart systemd services

Works with setuid (+s), meaning if set, no root password required.

## Usage:
- Compile

  ``cargo build --release``
- Set permissions

  ```
  sudo chown root target/release/adminctl
  sudo chmod u+s target/release/adminctl
  ```
- Move to /usr/bin or another PATH directory

  ``sudo mv target/release/adminctl /usr/bin``

- Use without sudo
  ```
  adminctl start my_service.service
  adminctl stop my_service.service
  adminctl restart my_service.service
  ```
