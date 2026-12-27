import io
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import free_assets


LISTING_ID = "3dc62a92-623c-4641-8adf-f820da772e40"
FAB_REQUEST = free_assets.Asset("fab-quixel", LISTING_ID, "texture-set/ice_2k.zip")


class FreeAssetTest(unittest.TestCase):
    def test_manifest_rejects_unlisted_sources_and_unsafe_selectors(self):
        for source, asset_id, variant in [
            ("unlisted", "snow", "Diffuse/2k/png"),
            ("polyhaven", "../snow", "Diffuse/2k/png"),
            ("fab-quixel", LISTING_ID, "unreal-engine/ice.zip"),
            ("fab-quixel", LISTING_ID, "texture-set/../../ice.zip"),
        ]:
            with self.subTest(source=source, asset_id=asset_id, variant=variant):
                with self.assertRaises(free_assets.AssetError):
                    free_assets.parse_manifest([dict(source=source, id=asset_id, variant=variant)])

    def test_cross_vendor_redirect_is_rejected(self):
        guard = free_assets.AllowlistedRedirects(free_assets.SOURCES["polyhaven"].file_hosts)
        for target in [
            "https://dl.polyhaven.org.evil.example/file.png",
            "https://dl.polyhaven.org@evil.example/file.png",
            "https://ambientcg.com/get?file=Ice.zip",
            "http://dl.polyhaven.org/file.png",
        ]:
            with self.subTest(target=target), self.assertRaises(free_assets.AssetError):
                guard.redirect_request(None, None, 302, "", {}, target)

    def test_fab_never_requests_download_info_without_acceptance(self):
        with patch.object(free_assets, "read_json") as read_json:
            with self.assertRaisesRegex(free_assets.AssetError, "Fab EULA"):
                free_assets.resolve_fab(FAB_REQUEST, False)
            read_json.assert_not_called()

    def test_fab_refuses_unapproved_seller_and_paid_or_legacy_licenses(self):
        licenses = [
            {"slug": slug, "group": "standard", "isFree": True}
            for slug in ("personal", "professional")
        ]
        details = {
            "uid": LISTING_ID,
            "user": {"sellerId": free_assets.QUIXEL_SELLER},
            "externalUrl": None,
            "isFree": True,
            "isMature": False,
            "licenses": licenses,
            "assetFormats": [{"assetFormatType": {"code": "texture-set"}}],
        }
        for overrides in [
            {"user": {"sellerId": "unapproved-seller"}},
            {"isFree": False},
            {"licenses": [licenses[0], {**licenses[1], "isFree": False}]},
            {"licenses": [{**licenses[0], "group": "legacy"}, licenses[1]]},
        ]:
            with self.subTest(overrides=overrides), patch.object(
                free_assets, "read_json", return_value={**details, **overrides}
            ) as read_json:
                with self.assertRaises(free_assets.AssetError):
                    free_assets.resolve_fab(FAB_REQUEST, True)
                read_json.assert_called_once()

    def test_wrong_pinned_checksum_leaves_no_download(self):
        asset = free_assets.Asset("polyhaven", "snow_01", "Diffuse/2k/png", "0" * 64)
        resolved = free_assets.Download(
            "snow.png", "https://dl.polyhaven.org/file/snow.png", 3, "CC0-1.0"
        )
        with tempfile.TemporaryDirectory() as directory, patch.object(
            free_assets, "open_https", return_value=io.BytesIO(b"abc")
        ):
            path = Path(directory)
            with self.assertRaisesRegex(free_assets.AssetError, "SHA-256"):
                free_assets.fetch(asset, resolved, path)
            self.assertEqual(list(path.rglob("*.*")), [])


if __name__ == "__main__":
    unittest.main()
