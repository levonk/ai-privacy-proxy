test -z $DEVBOX_COREPACK_ENABLED || corepack enable --install-directory "/Users/micro/p/gh/levonk/ai-privacy-proxy/.devbox/virtenv/nodejs/corepack-bin/"
test -z $DEVBOX_COREPACK_ENABLED || export PATH="/Users/micro/p/gh/levonk/ai-privacy-proxy/.devbox/virtenv/nodejs/corepack-bin/:$PATH"
export UV_PROJECT_ENVIRONMENT="$VENV_DIR"
/Users/micro/p/gh/levonk/ai-privacy-proxy/.devbox/virtenv/python3/bin/venvShellHook.sh
echo '🔧 Welcome to the Boilerplate Shared Partials development shell!'
echo '📁 Shared templates location: $(pwd)'