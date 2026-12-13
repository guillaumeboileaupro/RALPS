.PHONY: test models
test:
	cargo test
	python3 -m unittest discover -s experiments
models:
	python3 experiments/models.py
