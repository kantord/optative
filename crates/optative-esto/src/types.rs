// esto.d.ts is assembled at build time (build.rs + ts-rs) and written to $OUT_DIR.
pub const ESTO_DTS: &str = include_str!(concat!(env!("OUT_DIR"), "/esto.d.ts"));

/// esto-specific tsconfig written by `esto types` and used by `esto type-check`.
/// Not a general-purpose tsconfig — scoped only to esto scripts.
pub const ESTO_TSCONFIG: &str = r#"{
  "compilerOptions": {
    "target": "ESNext",
    "module": "ESNext",
    "moduleResolution": "bundler",
    "jsx": "react",
    "jsxFactory": "h",
    "jsxFragmentFactory": "Fragment",
    "strict": true,
    "noEmit": true,
    "skipLibCheck": true
  },
  "contentMappers": [
    { "package": "./esto-content-mapper" }
  ],
  "include": [
    "**/*.op.tsx",
    "**/*.op.jsx",
    "**/*.op.mdx",
    "esto.d.ts"
  ]
}
"#;

/// Directory, next to the tsconfig, of the package its `contentMappers` names.
pub const MAPPER_DIR: &str = "esto-content-mapper";

/// `package.json` of the content mapper that lets TypeScript read `.op.mdx` files.
/// TypeScript only knows mappers as npm packages, so this one is a manifest around
/// the `esto` binary. A compiler's incremental cache is keyed on the version.
pub const MAPPER_PACKAGE: &str = concat!(
    r#"{
  "name": "esto-content-mapper",
  "version": ""#,
    env!("CARGO_PKG_VERSION"),
    r#"",
  "private": true,
  "typescript": {
    "contentMapper": {
      "exec": ["esto", "content-mapper"],
      "extensions": [".op.mdx"]
    }
  }
}
"#
);
