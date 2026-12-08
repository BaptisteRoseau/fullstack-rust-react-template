'use strict'

const fs = require('fs')
const path = require('path')

const js = require('@eslint/js')
const tsPlugin = require('@typescript-eslint/eslint-plugin')
const tsParser = require('@typescript-eslint/parser')
const vitestPlugin = require('@vitest/eslint-plugin')
const checkFilePlugin = require('eslint-plugin-check-file')
const cssModulesPlugin = require('eslint-plugin-css-modules')
const prettierConfig = require('eslint-config-prettier')
const importPlugin = require('eslint-plugin-import')
const jestDomPlugin = require('eslint-plugin-jest-dom')
const jsxA11yPlugin = require('eslint-plugin-jsx-a11y')
const prettierPlugin = require('eslint-plugin-prettier')
const reactPlugin = require('eslint-plugin-react')
const reactHooksPlugin = require('eslint-plugin-react-hooks')
const testingLibraryPlugin = require('eslint-plugin-testing-library')
const globals = require('globals')

const reactVersion = require('./node_modules/react/package.json').version

const TS_FILES = ['**/*.ts', '**/*.tsx']

// The converter layer only exists if nothing can bypass it: outside src/api the
// generated SDK is unreachable, and a domain is reachable only through its
// barrel. Both public names live one level down -- @/api/domains/<domain> and
// @/api/hooks/useApiXxx -- so the patterns block what sits deeper than either.
// Repeated into every no-restricted-imports block below, because a later flat
// config block replaces the rule rather than adding to it.
const API_BOUNDARY_PATTERNS = [
    {
        group: ['@/api/generated', '@/api/generated/*'],
        message:
            'Wire types stay inside src/api. Import the domain type from @/api/domains/<domain> instead.',
    },
    {
        group: [
            '@/api/domains/*/*',
            '@/api/domains/*/*/**',
            '@/api/hooks/*/*',
            '@/api/hooks/*/*/**',
        ],
        message:
            'Import a domain through its barrel: @/api/domains/<domain>, or @/api/hooks/useApiXxx.',
    },
]

// MSW handlers and the fixtures feeding them must speak the wire shape, and the
// compiler only enforces that if they can name the generated types.
const MOCK_BOUNDARY_PATTERNS = API_BOUNDARY_PATTERNS.slice(1)
const TEST_FILES = [
    'src/**/*.test.{ts,tsx}',
    'src/test-utils/**/*.{ts,tsx}',
    'src/**/__mocks__/**/*.{ts,tsx}',
]

// import/no-restricted-paths resolves every import, alias or relative, to the
// file it reaches, so a `../../pages/Home` is caught like an `@/pages/Home`. Its
// paths are absolute: the `except` globs are matched as written, unlike `from`.
const SRC = path.join(__dirname, 'src')
const src = (...parts) => path.join(SRC, ...parts)
const listFolders = (dir) =>
    fs
        .readdirSync(dir, { withFileTypes: true })
        .filter((entry) => entry.isDirectory())
        .map((entry) => entry.name)
const SRC_FOLDERS = listFolders(SRC)
const ROOT_FILES = fs
    .readdirSync(SRC)
    .filter((name) => /\.tsx?$/.test(name))
    .map((name) => src(name))
const PAGES = listFolders(src('pages'))
const DOMAINS = listFolders(src('api/domains'))
const foldersExcept = (...excluded) =>
    SRC_FOLDERS.filter((folder) => !excluded.includes(folder)).map((folder) =>
        src(folder),
    )

// The rows of the folder table in src/README.md. A row lists what the folder
// may import; every other src/ folder is denied. An entry naming a file inside
// a folder, such as `router/constants`, allows that file only. `pages/`, `api/`
// and `test-utils/` have zones of their own below.
const LAYER_TABLE = {
    'design-system': ['utils', 'types', 'css', 'hooks', 'img'],
    components: [
        'design-system',
        'api',
        'hooks',
        'stores',
        'contexts',
        'constants',
        'i18n',
        'img',
        'types',
        'utils',
        'router/constants',
    ],
    layouts: ['components', 'design-system'],
    router: ['pages', 'layouts', 'components'],
    hooks: ['utils', 'types'],
    utils: ['types', 'constants'],
    stores: ['constants', 'i18n'],
}

const allowedFolders = (allowed) => allowed.map((entry) => entry.split('/')[0])
const allowedFiles = (allowed) => allowed.filter((entry) => entry.includes('/'))

const layerTableZones = Object.entries(LAYER_TABLE).flatMap(
    ([folder, allowed]) => [
        {
            target: src(folder),
            from: foldersExcept(folder, ...allowedFolders(allowed)),
            message: `src/${folder} may only import ${allowed.join(', ')}. See src/README.md.`,
        },
        ...allowedFiles(allowed).map((entry) => {
            const [parent, ...rest] = entry.split('/')
            return {
                target: src(folder),
                from: src(parent),
                except: [`./${rest.join('/')}.ts`],
                message: `src/${folder} may import ${entry} only, nothing else from src/${parent}. See src/README.md.`,
            }
        }),
    ],
)

const UI_FOLDERS = [
    'components',
    'contexts',
    'css',
    'design-system',
    'hooks',
    'i18n',
    'img',
    'layouts',
    'pages',
    'router',
    'stores',
    'test-utils',
].filter((folder) => SRC_FOLDERS.includes(folder))

const RESTRICTED_PATH_ZONES = [
    ...layerTableZones,
    {
        target: src('components'),
        from: src('api'),
        except: ['./domains', './hooks'],
        message:
            'Components reach the API through @/api/domains/<domain> or @/api/hooks/useApiXxx.',
    },
    {
        target: src('api'),
        from: UI_FOLDERS.map((folder) => src(folder)),
        message: 'src/api imports nothing from the UI layers.',
    },
    {
        target: src('api/hooks'),
        from: [
            src('api/generated'),
            src('api/client.ts'),
            src('api/errors.ts'),
        ],
        message: 'A hook reaches the backend only through a domain barrel.',
    },
    {
        target: src('api/hooks'),
        from: [src('api/domains/*/**')],
        except: [src('api/domains/*/index.ts')],
        message:
            'A hook imports a domain through its barrel: @/api/domains/<domain>.',
    },
    {
        target: [...foldersExcept('api', 'test-utils'), ...ROOT_FILES],
        from: [src('api/domains/*/**'), src('api/hooks/*/**')],
        except: [src('api/domains/*/index.ts'), src('api/hooks/*/index.ts')],
        message:
            'Import a domain through its barrel: @/api/domains/<domain>, or @/api/hooks/useApiXxx.',
    },
    {
        target: [
            ...foldersExcept('api', 'test-utils'),
            ...ROOT_FILES,
            src('api/hooks'),
            ...DOMAINS.map((domain) =>
                src('api/domains', domain, `!(converters|${domain}).ts`),
            ),
        ],
        from: src('api/generated'),
        message:
            "Only api/client.ts, api/errors.ts and a domain's <domain>.ts and converters.ts may import api/generated.",
    },
    ...DOMAINS.map((domain) => ({
        target: src('api/domains', domain),
        from: src('api/domains'),
        except: [`./${domain}`],
        message: 'A domain never imports another domain.',
    })),
    ...PAGES.map((page) => ({
        target: src('pages', page),
        from: src('pages'),
        except: [`./${page}`],
        message:
            'Pages must not import each other. Move shared code to src/components.',
    })),
    {
        target: [
            ...foldersExcept('pages', 'router', 'test-utils'),
            ...ROOT_FILES,
        ],
        from: src('pages'),
        message: 'Only src/router imports a page.',
    },
    {
        target: src('router'),
        from: [src('pages/*/**')],
        except: [src('pages/*/index.ts')],
        message: 'The router imports a page through its index.ts only.',
    },
    {
        target: [
            ...foldersExcept('test-utils'),
            ...ROOT_FILES.filter((file) => file !== src('main.tsx')),
        ],
        from: src('test-utils'),
        message: 'Test helpers stay out of the production code.',
    },
    {
        target: src('main.tsx'),
        from: src('test-utils'),
        except: ['./enableMocking.ts'],
        message:
            'main.tsx may only import test-utils/enableMocking, which is dropped from production builds.',
    },
]

module.exports = [
    {
        ignores: [
            'node_modules/**',
            'public/mockServiceWorker.js',
            'generators/**',
            'src/api/generated/**',
            'src/i18n/locales/**',
        ],
    },
    js.configs.recommended,
    { ...reactPlugin.configs.flat.recommended, files: TS_FILES },
    { ...reactHooksPlugin.configs.flat.recommended, files: TS_FILES },
    { ...jsxA11yPlugin.flatConfigs.recommended, files: TS_FILES },
    { ...importPlugin.flatConfigs.recommended, files: TS_FILES },
    { ...importPlugin.flatConfigs.typescript, files: TS_FILES },
    { ...testingLibraryPlugin.configs['flat/react'], files: TEST_FILES },
    { ...jestDomPlugin.configs['flat/recommended'], files: TEST_FILES },
    { ...vitestPlugin.configs.recommended, files: TEST_FILES },
    {
        files: TEST_FILES,
        languageOptions: {
            globals: vitestPlugin.environments.env.globals,
        },
    },
    {
        files: TS_FILES,
        plugins: {
            '@typescript-eslint': tsPlugin,
            'css-modules': cssModulesPlugin,
            prettier: prettierPlugin,
        },
        languageOptions: {
            parser: tsParser,
            parserOptions: { ecmaFeatures: { jsx: true } },
            globals: {
                ...globals.browser,
                ...globals.node,
                ...globals.es2021,
            },
        },
        settings: {
            react: { version: reactVersion },
            'import/resolver': { typescript: {} },
        },
        rules: {
            'no-undef': 'off',
            ...tsPlugin.configs.recommended.rules,
            ...prettierConfig.rules,
            'prettier/prettier': ['error', {}, { usePrettierrc: true }],
            'import/no-cycle': 'error',
            'linebreak-style': ['error', 'unix'],
            'import/order': [
                'error',
                {
                    groups: [
                        'builtin',
                        'external',
                        'internal',
                        'parent',
                        'sibling',
                        'index',
                        'object',
                    ],
                    'newlines-between': 'always',
                    alphabetize: { order: 'asc', caseInsensitive: true },
                },
            ],
            'import/default': 'off',
            'import/no-named-as-default-member': 'off',
            'import/no-named-as-default': 'off',
            'react/prop-types': 'off',
            'react/react-in-jsx-scope': 'off',
            'jsx-a11y/anchor-is-valid': 'off',
            '@typescript-eslint/no-unused-vars': ['error'],
            '@typescript-eslint/explicit-function-return-type': ['off'],
            '@typescript-eslint/explicit-module-boundary-types': ['off'],
            '@typescript-eslint/no-empty-function': ['off'],
            '@typescript-eslint/no-explicit-any': ['error'],
            'css-modules/no-undef-class': 'error',
        },
    },
    {
        files: ['e2e/**/*.ts', 'playwright.config.ts'],
        rules: {
            'react-hooks/rules-of-hooks': 'off',
        },
    },
    {
        files: TS_FILES,
        ignores: ['src/api/**'],
        rules: {
            'no-restricted-imports': [
                'error',
                { patterns: API_BOUNDARY_PATTERNS },
            ],
        },
    },
    {
        files: ['src/design-system/**'],
        rules: {
            'no-restricted-imports': [
                'error',
                {
                    patterns: [
                        {
                            group: [
                                '@/api/*',
                                '@/api/domains/*',
                                '@/contexts/*',
                                '@/components/*',
                                '@/pages/*',
                                '@/layouts/*',
                            ],
                            message:
                                'The design system must stay domain-agnostic.',
                        },
                        ...API_BOUNDARY_PATTERNS,
                    ],
                },
            ],
        },
    },
    {
        files: ['src/pages/*/**'],
        rules: {
            'no-restricted-imports': [
                'error',
                {
                    patterns: [
                        {
                            group: ['@/pages/*/*'],
                            message:
                                'Pages must not import each other. Move shared code to src/components.',
                        },
                        ...API_BOUNDARY_PATTERNS,
                    ],
                },
            ],
        },
    },
    {
        files: ['src/test-utils/**/*.{ts,tsx}'],
        rules: {
            'no-restricted-imports': [
                'error',
                { patterns: MOCK_BOUNDARY_PATTERNS },
            ],
        },
    },
    {
        files: ['src/**/*.{ts,tsx}'],
        ignores: [...TEST_FILES, 'src/**/*.stories.tsx'],
        rules: {
            'import/no-restricted-paths': [
                'error',
                { basePath: __dirname, zones: RESTRICTED_PATH_ZONES },
            ],
        },
    },
    {
        files: ['src/api/**/*.{ts,tsx}'],
        ignores: [...TEST_FILES, 'src/api/errors.ts'],
        rules: {
            'no-restricted-imports': [
                'error',
                {
                    patterns: [
                        {
                            group: ['@lingui/*'],
                            message:
                                'src/api holds no UI text. api/errors.ts is the one exception, pending a decision on where useApiErrorMessage lives.',
                        },
                    ],
                },
            ],
        },
    },
    {
        files: ['src/**/*.{ts,tsx}'],
        plugins: { 'check-file': checkFilePlugin },
        rules: {
            'check-file/folder-naming-convention': [
                'error',
                {
                    'src/pages/*/': 'PASCAL_CASE',
                    'src/layouts/*/': 'PASCAL_CASE',
                    'src/api/*/': 'CAMEL_CASE',
                    'src/api/domains/*/': 'CAMEL_CASE',
                    'src/api/hooks/*/': 'CAMEL_CASE',
                },
            ],
            'check-file/filename-naming-convention': [
                'error',
                {
                    'src/{hooks,utils,types,router,stores,constants}/**/*.{ts,tsx}':
                        'CAMEL_CASE',
                    'src/api/**/*.{ts,tsx}': 'CAMEL_CASE',
                },
                { ignoreMiddleExtensions: true },
            ],
        },
    },
]
