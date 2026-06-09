.PHONY: doctrine

doctrine:
	@grep -R "Everything else is projection" README.md docs || true
	@grep -R "must not" docs crates || true
