.PHONY: test run install

install:
	pip install -e .

test:
	PYTHONPATH=src python -m unittest discover -s tests -v

run:
	python -m software_world_of_warcraft_2026 --list
# axyk-160d
