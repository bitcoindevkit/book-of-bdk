default:
  just --list

# Build the website
build:
  uv run zensical build
  uv run zensical build -f zensical.es.toml

# Serve the site locally
serve:
  uv run zensical serve

# Serve the Spanish site locally
serve-es:
  uv run zensical serve -f zensical.es.toml

clean:
  rm -rf .cache/
  rm -rf site/
  rm -rf .venv/
