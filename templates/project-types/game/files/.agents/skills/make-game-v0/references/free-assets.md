# Free game asset downloads

When the project owner has authorized free asset downloads, agents can
obtain any zero-cost asset relevant to the game through the supported
routes below. Confirm that its license covers the game's intended use.
Use the public API routes with no account tokens or stored credentials.
The downloader performs real downloads. It leaves archives unopened.

| Manifest source | Approved publisher and conditions |
| --- | --- |
| `polyhaven` | Poly Haven's public API and official asset CDN. The downloaded assets are CC0. Tool output identifies its source. [API](https://polyhaven.com/our-api) · [Asset license](https://polyhaven.com/license) |
| `ambientcg` | ambientCG's public v3 API and official asset CDN. The downloaded assets are CC0. [API](https://docs.ambientcg.com/api/v3/assets/) · [Asset license](https://docs.ambientcg.com/license/) |
| `fab-quixel` | Quixel Megascans' verified Fab seller. The downloader requires both Fab Standard tiers to be free for an unattended download and selects a portable file. Paid, mixed-tier, external-hosted, legacy and other sellers' listings are outside this route. [Agent API](https://www.fab.com/llms.txt) · [Fab Standard EULA](https://www.fab.com/eula) |

The Fab Agent API requires each downloading user to accept the applicable
agreement at least once per project. Show this prompt as written and wait
for an affirmative reply before setting the flag.

> I have read and agree to the [Fab End User License Agreement](https://www.fab.com/eula).

Record the acceptance in the project's agent context or private user
settings. A general authorization to download free assets does not serve
as this legal acceptance. The flag attests to a specific user's consent,
so other collaborators accept for themselves.

## Reproduce a download

Create a JSON array of exact variants. The optional `sha256` pins the
bytes. Copy it from the verified receipt after the initial download.

```json
[
  {"source":"polyhaven","id":"snow_01","variant":"Diffuse/2k/png"},
  {"source":"ambientcg","id":"Leather005","variant":"Leather005_1K-JPG.zip"},
  {"source":"fab-quixel","id":"3dc62a92-623c-4641-8adf-f820da772e40","variant":"texture-set/ice_wall_uebjabcr_2k.zip"}
]
```

```sh
python3 .agents/skills/make-game-v0/scripts/free_assets.py manifest.json \
  --output "$asset_staging_dir" --fab-eula-accepted
```

Omit the Fab flag for a CC0-only manifest. The script accepts only the
approved source names, verifies candidate files against the official
metadata and checks each HTTPS target and redirect against exact host
names. A missing variant, changed checksum or redirected host fails
closed. It uses one selected file per entry and never substitutes another
variant. It records SHA-256, sizes and license information in
`receipts.json` and omits temporary signed URLs.

Keep originals in private project staging, review the contents and copy
only the files the game needs into its asset pipeline. Keep Fab sources
limited to authorized project collaborators. Store asset IDs and pinned
variants with the project so someone else can reproduce the inputs.
Record paid acquisitions separately according to the project's approval
and cost-tracking rules.
