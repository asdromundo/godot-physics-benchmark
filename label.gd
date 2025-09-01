extends Label

var elapsed_time := 0.0

func _physics_process(delta: float) -> void:
	elapsed_time += delta
	if elapsed_time >= 1.0:
		self.text = "fps: " + str(Engine.get_frames_per_second()) + "balls: " + str($"../EcsSpawner".ball_count)
		elapsed_time = 0.0
