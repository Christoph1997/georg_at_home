from georg_task_manager.tasks.StartFaceTracking import StartFaceTracking
from georg_task_manager.tasks.StopFaceTracking import StopFaceTracking
from georg_task_manager.tasks.priority import TaskPriority
from georg_task_manager.tasks.FaceFollow import FaceFollow#, GestureOfferCloseHand, GestureCloseHand, GestureOpenHand, GestureGreetPerson, GestureLookAt, GestureOfferHand, GesturePointTo
from georg_task_manager.tasks.GestureOfferCloseHand import GestureOfferCloseHand



def get_mission():
    print("[MISSION] Qualification started")

    return [

        # start vision models
        #StartFaceTracking(priority=TaskPriority.MID),

        GestureOfferCloseHand(
            pib_side = "left",
            pib_mode = "horizontal_hand",
            wait_time = 5.0,
            priority = TaskPriority.LOW
        ),

        # start looking at person
        #FaceFollow(),

       
        # stop vision models
        #StopFaceTracking(priority=TaskPriority.MID),
    ]