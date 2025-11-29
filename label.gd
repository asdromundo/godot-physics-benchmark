extends Label

var elapsed_time := 0.0
@onready var headless : bool = DisplayServer.get_name() == "headless"

func _physics_process(delta: float) -> void:
	elapsed_time += delta
	if elapsed_time >= 1.0:
		var string = "fps: " + str(Engine.get_frames_per_second()) + "balls: " + str($"../EcsSpawner".ball_count)
		if headless:
			print(string)
		else:
			self.text = string
			
		elapsed_time = 0.0
