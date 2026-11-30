# FaceFollow.py
from .base import BaseTask
from .timeout_watcher import wait_for_action_result
from .priority import TaskPriority
from geometry_msgs.msg import Vector3
from pib_facefollow_action.action import PibFaceFollowInterface


class FaceFollow(BaseTask):

    def __init__(
        self,
        priority: TaskPriority = TaskPriority.MID
    ):
        super().__init__("face_follow", priority)
        self.mode = "face_follow"

    async def run(self, robot, state):

        print(f"[TASK] Gesture {self.mode}: Started")

        goal_msg = PibFaceFollowInterface.Goal()
        goal_msg.use_yunet = True
        goal_msg.no_tilt = False
        goal_msg.gain = 0.3
        goal_msg.return_home = True

        state.is_following_face = True

        print("[TASK] Sending action goal...")

        try:
            result = await wait_for_action_result(
                robot.face_follow_client,
                goal_msg,
                timeout=30.0,
                abort_check=lambda: getattr(
                    state, "abort_requested", False
                ),
            )

            print(f"[TASK] Action result received: {result}")

        except Exception as exc:
            print(f"[TASK] Action exception: {exc}")
            state.is_following_face = False
            return False

        finally:
            state.is_following_face = False

        if result is None:
            print("[TASK] Face Follow: NO RESULT")
            return False

        print(f"[TASK] Success: {result.success}")
        print(f"[TASK] Message: {result.message}")

        if not result.success:
            print("[TASK] Face Follow: FAILED")
            return False

        print("[TASK] Face Follow: Finished successfully")
        return True

#        result = await wait_for_action_result(
#            robot.face_follow_client,
#            goal_msg,
#            timeout = 30.0,
#            abort_check = lambda: getattr(state, "abort_requested", False),
#        )
#
#        state.is_following_face = False
#
#        # Debug: hier steht die Fehlerursache vom Server
#        if result is not None:
#            print(f"[TASK] Face Follow: success={result.success} message={getattr(result, 'message', '')}")
#
#        if result is None:
#            print(f"[TASK] Face Follow: REJECTED/TIMEOUT/ABORTED")
#            return False
#
#        if result.success != 0:
#            print(f"[TASK] Face Follow: FAILED")
#            return False
#
#        print(f"[TASK] Gesture: Finished successfully")
#        return True