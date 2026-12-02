# face_ui

Face display for Georg: draws the pib eyes and shows simple on-screen dialogs.

Runs `pib_ui_rs` (Rust, Bevy + r2r) from [georg_face/](./georg_face/).
See its [README](./georg_face/README.md) for full interface details.

## ROS interface

| Name             | Type                                        | Purpose                                              |
|------------------|---------------------------------------------|------------------------------------------------------|
| `/face/emotion`  | topic `std_msgs/String`                     | `idle`, `happy`, `sleepy`, `surprised`               |
| `/face_center`   | topic `std_msgs/Float32MultiArray`          | Eye target, `x`/`y` in `-1..1` (camera image)        |
| `/face/confirm`  | action `pib_face_interfaces/action/Confirm` | Yes/No question (`0` no, `1` yes, `2` timeout)       |
| `/face/ask_text` | action `pib_face_interfaces/action/AskText` | On-screen keyboard, returns the typed `text`         |

Only one dialog can be open at a time; further goals are rejected.

```bash
ros2 topic pub --once /face/emotion std_msgs/msg/String "data: 'happy'"
ros2 action send_goal /face/confirm pib_face_interfaces/action/Confirm "{question: 'Grab that bottle?'}"
```

## Build & run

```bash
./projectctl.bash build
./projectctl.bash up
```

The source code lives in [georg_face/](./georg_face/). Changes there are picked up by the next build.

## Display

The window is drawn on the host's X server (`DISPLAY`, `/tmp/.X11-unix` and `$XAUTHORITY` are passed through).

`F11` toggles fullscreen, `Esc` closes the app (the container restarts it).
