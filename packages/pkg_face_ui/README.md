# face_ui

Face display for Georg: draws the pib eyes and shows simple on-screen dialogs.

Runs `pib_ui_rs` (Rust, Bevy + r2r) from [georg_face](https://github.com/Christoph1997/georg_face).
See that repo for full interface details.

## ROS interface

| Name             | Type                                        | Purpose                                              |
|------------------|---------------------------------------------|------------------------------------------------------|
| `/face/emotion`  | topic `std_msgs/String`                     | `idle`, `happy`, `sleepy`, `surprised`               |
| `/face/gaze`     | topic `geometry_msgs/Point`                 | Eye target, `x`/`y` in `-1..1` (camera image)        |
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

The repo is cloned at build time and cached by Docker. To pull new commits from `georg_face`, bump `ENV REBUILD=1` in the [Dockerfile](./Dockerfile).

## Display

The window is drawn on the host's X server (`DISPLAY`, `/tmp/.X11-unix` and `$XAUTHORITY` are passed through).

`F11` toggles fullscreen, `Esc` closes the app (the container restarts it).
