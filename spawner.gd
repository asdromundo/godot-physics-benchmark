extends Node3D

var ball_scene := preload("res://ball.tscn")
var ball_count := 0

func _physics_process(_delta: float) -> void:
	var ball := ball_scene.instantiate()
	ball.position = Vector3(cos(randi()), 2.0, sin(randi()))
	add_child(ball)
	ball_count += 1
