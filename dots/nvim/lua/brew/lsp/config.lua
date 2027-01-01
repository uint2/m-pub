-- vim:fmr=--<,-->
local lsp = require('brew.lsp')

-- vim.lsp.log.set_level('trace')

--< GoLang
lsp.add['gopls'] = {
  filetypes = { 'go' },
  root_markers = { 'go.mod', '.git' },
} -->
--< Python
lsp.add['pyright'] = {
  filetypes = { 'python' },
  cmd = { 'pyright-langserver', '--stdio' },
  root_markers = { '.git' },
  settings = {
    python = {
      analysis = {
        useLibraryCodeForTypes = true,
      },
    },
  },
} -->
--< Lua LS (lua-language-server)
lsp.add['lua_ls'] = {
  filetypes = { 'lua' },
  cmd = { 'lua-language-server' },
  settings = {
    Lua = {
      runtime = { version = 'LuaJIT' },
      diagnostics = {
        globals = { 'vim', 'awesome', 'client', 'root', 'screen' },
      },
      workspace = {
        checkThirdParty = false,
        library = {
          vim.env.VIMRUNTIME,
          '/usr/share/awesome/lib/',
        },
      },
      telemetry = { enable = false },
    },
  },
} -->
--< Clang
lsp.add['clang'] = {
  filetypes = { 'c', 'cpp' },
  cmd = { 'clangd' },
} -->
--< Zig LS
lsp.add['zls'] = {
  filetypes = { 'zig', 'zir' },
  cmd = { 'zls' },
  root_markers = { 'zls.json', 'build.zig', '.git' },
  on_attach = function(_, bufnr)
    local x = { buffer = bufnr, noremap = true }
    vim.keymap.set('n', 'gD', vim.lsp.buf.definition, x)
    vim.keymap.set('n', 'gd', vim.lsp.buf.declaration, x)
  end,
} -->
--< TypeScript LS
lsp.add['ts_ls'] = {
  filetypes = {
    'javascriptreact',
    'typescriptreact',
    'javascript',
    'typescript',
  },
  cmd = { 'typescript-language-server', '--stdio' },
  root_markers = { 'tsconfig.json', 'jsconfig.json', 'package.json', '.git' },
} -->
--< Cucumber
lsp.add['cucumber_language_server'] = {
  filetypes = { 'cucumber' },
  -- root_dir = vim.fn.getcwd(),
  root_markers = { 'MODULE.bazel', 'MODULE.bazel.lock' },
  cmd = { 'cucumber-language-server', '--stdio' },
  settings = {
    cucumber = {
      glue = {
        '**/src/test/java/**/*.java',
        '*/src/test/java/**/*.java',
        'src/test/java/**/*.java',
        '**/*step_def*.rs',
        '**/step_def*.rs',
      },
    },
  },
} -->
--< Rust with Bazel
local rust_with_bazel = true

if not rust_with_bazel then
  lsp.add['rust_analyzer'] = {
    filetypes = { 'rust' },
    cmd = { 'rust-analyzer' },
    root_markers = { 'Cargo.toml', 'rust-project.json' },
    settings = {
      ['rust-analyzer'] = {
        cargo = {
          allTargets = true,
          features = 'all',
        },
        check = {
          allTargets = true,
        },
        imports = { granularity = { group = 'item' } },
        procMacro = {
          -- Ignoring this fixed LSP go-to-definition within `#[tokio::test]`.
          -- https://github.com/rust-lang/rust-analyzer/issues/12362
          -- ['tokio-macros'] = { 'test' },
          -- ignored = { },
        },
      },
    },
  }
else
  local rust_analyzer =
    '/home/khang/.cache/bazel/_bazel_khang/6ee0bc0cdbd63d0b04f3e028f356586f/external/rules_rust++rust+rust_linux_x86_64__stable__rust_analyzer/bin/rust-analyzer'
  lsp.add['rust_analyzer'] = {
    filetypes = { 'rust' },
    root_dir = '/home/khang/mono/bazel',
    -- root_markers = { 'MODULE.bazel', 'MODULE.bazel.lock' },
    --------------------------------------------------

    cmd = {
      '/home/khang/.cache/bazel/_bazel_khang/e3e4791902e93df8383e4591625c7bb3/external/rules_rust++rust+rust_linux_x86_64__stable__rust_analyzer/bin/rust-analyzer',
    },
    settings = {
      ['rust-analyzer'] = {
        workspace = {
          discoverConfig = {
            command = {
              '/home/khang/mono/bazel/.rules_rust_analyzer/discover_bazel_rust_project.exe',
              '{arg}',
            },
            progressLabel = 'rules_rust',
            filesToWatch = {
              'BUILD',
              'BUILD.bazel',
              'MODULE.bazel',
              'WORKSPACE',
              'WORKSPACE.bazel',
            },
          },
        },
        rustfmt = {
          overrideCommand = {
            '/home/khang/.cache/bazel/_bazel_khang/cache/repos/v1/contents/46056b6b883ee698f50da01b7ed79a2ca0525011d7897fa0d5fed8770a52f69f/87626031-11e6-41e7-a564-034c7f0bfa12/bin/rustfmt',
          },
        },
        lens = { enable = true },
      },
    },

    --------------------------------------------------
  }
end -->
