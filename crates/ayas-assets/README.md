# ayas-assets

Asset manifest for Ayas (M1, layer L1):

- `scan_public(dir)` walks `public/`, hashes every file with SHA-256 and produces a
  `Manifest` of `Asset` entries with original and hashed URLs (`/assets/<stem>.<hash12>.<ext>`).
- `copy_public(public_dir, out_dir)` copies each file to `out_dir/assets/<hashed_name>` and
  writes `out_dir/assets/manifest.json`.
- `content_type_for(path)` maps common extensions to MIME types.

Embedding into the binary and image processing are later milestones (M2/M3).
