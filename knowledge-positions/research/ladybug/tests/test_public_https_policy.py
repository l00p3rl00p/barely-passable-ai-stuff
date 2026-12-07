"""JITK-PUB-001: locator identity is independent of public-host provisioning.

This first regression exercises the local identity boundary only; it does not
certify network destination safety or actual public-source read/resolve.
"""
import hashlib
import os
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from remote_sources import AccessFailure, locator


class PublicHTTPSLocatorTests(unittest.TestCase):
    def test_unlisted_public_original_has_canonical_identity(self):
        url = 'https://www.rfc-editor.org/rfc/rfc9110.html'
        with patch.dict(os.environ, {'JITK_LADYBUG_REMOTE_HOSTS': ''}):
            self.assertEqual(locator(url), 'remote/' + hashlib.sha256(url.encode()).hexdigest() + '/rfc9110.html')

    def test_credential_bearing_and_non_https_locators_still_refused(self):
        with patch.dict(os.environ, {'JITK_LADYBUG_REMOTE_HOSTS': 'www.rfc-editor.org'}):
            for url in (
                'https://user:secret@www.rfc-editor.org/rfc/rfc9110.html',
                'https://www.rfc-editor.org/rfc/rfc9110.html?token=secret',
                'https://www.rfc-editor.org/rfc/rfc9110.html#section',
                'http://www.rfc-editor.org/rfc/rfc9110.html',
            ):
                with self.subTest(url=url), self.assertRaises(AccessFailure):
                    locator(url)


if __name__ == '__main__':
    unittest.main()
