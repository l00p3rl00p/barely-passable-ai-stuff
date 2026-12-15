"""Deterministic unit checks for the private-source boundary, not live Dropbox acceptance."""
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
from urllib.error import URLError

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
import remote_sources as remote

FILE_ID='id:example-file-1'
REV='abcdef1234'
NAME='Private draft.docx'
LOCATOR=f'dropbox://file/{FILE_ID}/{REV}/Private%20draft.docx'
TOKEN='test-token-not-a-provider-secret'
BODY=b'independent byte-boundary test'

class Response:
    status=200
    def __init__(self,body,metadata=None):
        self.body=body
        self.headers={'Dropbox-API-Result':json.dumps(metadata)} if metadata else {}
    def __enter__(self): return self
    def __exit__(self,*args): pass
    def read(self,limit): return self.body[:limit]

class DropboxSourceTests(unittest.TestCase):
    def setUp(self):
        self.folder=tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.db=Path(self.folder.name)/'knowledge.lbdb'
        self.config=Path(str(self.db)+'.dropbox-read.json')
        self.write_config({'allowed_file_ids':[FILE_ID],'access_token':TOKEN})
        self.meta={'id':FILE_ID,'rev':REV,'name':NAME,'size':len(BODY),
                   'content_hash':hashlib.sha256(hashlib.sha256(BODY).digest()).hexdigest()}

    def write_config(self,value,mode=0o600):
        self.config.write_text(json.dumps(value))
        self.config.chmod(mode)

    def test_credential_safe_access_diagnostics(self):
        other=Path(self.folder.name)/'uncfg.lbdb'
        with self.assertRaisesRegex(ValueError,'dropbox_read_access_unconfigured') as e:
            remote.read_dropbox_config(other)
        details=remote.failure_details(e.exception)
        self.assertEqual(details['access']['reason'],'dropbox_read_access_unconfigured')
        self.assertNotIn(str(other),json.dumps(details))
        self.assertEqual(remote.failure_details(ValueError('dropbox_read_access_unavailable'))['access']['reason'],
                         'dropbox_read_access_unavailable')
        self.assertEqual(remote.failure_details(ValueError('provider said '+TOKEN)),{})
        self.assertEqual(remote.failure_details(OSError('provider said '+TOKEN)),{})
        known=remote.failure_details(remote.AccessFailure('http_access_denied',403))
        self.assertEqual(known['access']['http_status'],403)
        self.assertNotIn(TOKEN,json.dumps(known))

    def test_stable_identity_and_format(self):
        self.assertEqual(remote.dropbox_locator(LOCATOR),(FILE_ID,REV,NAME))
        key=remote.locator(LOCATOR)
        self.assertEqual(key,remote.locator(f'dropbox://file/{FILE_ID}/fedcba1234/Renamed.docx'))
        self.assertNotEqual(key,remote.locator(f'dropbox://file/id:other/{REV}/Private%20draft.docx'))
        self.assertEqual(remote.extractor_key(LOCATOR,key),key+'/'+NAME)
        self.assertEqual(remote.provenance(LOCATOR)['provider_revision'],REV)
        for bad in (LOCATOR+'?secret=value',LOCATOR+'#fragment',
                    LOCATOR.replace('file/','user@file/'),
                    LOCATOR.replace('Private%20draft.docx','..'),
                    LOCATOR.replace('Private%20draft.docx','etc%2Fpasswd'),
                    LOCATOR.replace('Private%20draft.docx','Private%2520draft.docx/extra'),
                    LOCATOR.replace('Private%20draft.docx','%FF'),
                    LOCATOR.replace('Private%20draft.docx','Private%20draft%2Edocx')):
            with self.assertRaisesRegex(ValueError,'source_inaccessible'):
                remote.locator(bad)

    def test_native_credential_file_exact_db_and_allowlist(self):
        self.assertEqual(remote.dropbox_credentials(self.db,FILE_ID)['access_token'],TOKEN)
        with self.assertRaisesRegex(ValueError,'source_inaccessible'):
            remote.dropbox_credentials(self.db,'id:unapproved')
        with self.assertRaisesRegex(ValueError,'dropbox_read_access_unconfigured'):
            remote.dropbox_credentials(Path(self.folder.name)/'other.lbdb',FILE_ID)
        self.config.chmod(0o644)
        with self.assertRaisesRegex(ValueError,'dropbox_read_access_unconfigured'):
            remote.dropbox_credentials(self.db,FILE_ID)
        self.config.unlink()
        target=Path(self.folder.name)/'credentials'
        target.write_text(json.dumps({'allowed_file_ids':[FILE_ID],'access_token':TOKEN}))
        target.chmod(0o600)
        self.config.symlink_to(target)
        with self.assertRaisesRegex(ValueError,'dropbox_read_access_unconfigured'):
            remote.dropbox_credentials(self.db,FILE_ID)

    def test_explicit_account_scope(self):
        self.db.touch()
        config={'access_scope':'account','access_token':TOKEN}
        result=remote.write_dropbox_credentials(self.db,config,replace=True)
        self.assertEqual(result['access_scope'],'account')
        self.assertIsNone(result['allowed_file_count'])
        self.assertEqual(remote.dropbox_credentials(self.db,'id:new-file'),config)
        self.assertNotIn(TOKEN,json.dumps(result))
        with self.assertRaisesRegex(ValueError,'dropbox_read_access_unconfigured'):
            remote.dropbox_credentials(Path(self.folder.name)/'other.lbdb',FILE_ID)
        for invalid in ({'access_scope':'all','access_token':TOKEN},
                        {'access_scope':'account','allowed_file_ids':[FILE_ID],'access_token':TOKEN},
                        {'allowed_file_ids':[],'access_token':TOKEN}):
            with self.assertRaises(ValueError):
                remote.validate_dropbox_config(invalid)
        with patch.object(remote.os,'isatty',return_value=True), patch('builtins.input',side_effect=['account','keep']):
            result=remote.configure_dropbox(self.db,replace=True)
        self.assertEqual(remote.dropbox_credentials(self.db,'id:another'),config)

    def test_installation_grant_covers_future_domains_and_fails_closed(self):
        state=Path(self.folder.name)
        self.db.touch()
        future=state/'databases'/'new'/'new.lbdb'
        config={'access_scope':'account','refresh_token':'test-refresh',
                'app_key':'test-app','app_secret':'test-app-secret'}
        with patch.dict(remote.os.environ,{'JITK_HOME':str(state)}):
            receipt=remote.write_dropbox_installation_credentials(state,config)
            self.assertEqual(receipt['authorization'],'installation')
            self.assertNotIn('test-refresh',json.dumps(receipt))
            self.assertEqual((state/'dropbox-read.json').stat().st_mode & 0o777,0o600)
            self.assertEqual(remote.dropbox_credentials(self.db,'id:other'),config)
            future.parent.mkdir(parents=True)
            future.touch()
            self.assertEqual(remote.dropbox_credentials(future,'id:new'),config)
            with self.assertRaisesRegex(ValueError,'already exist'):
                remote.write_dropbox_installation_credentials(state,config)
            (state/'dropbox-read.json').chmod(0o644)
            with self.assertRaisesRegex(ValueError,'dropbox_read_access_unconfigured'):
                remote.dropbox_credentials(self.db,FILE_ID)
            with tempfile.TemporaryDirectory() as external:
                with self.assertRaisesRegex(ValueError,'dropbox_read_access_unconfigured'):
                    remote.dropbox_credentials(Path(external)/'other.lbdb',FILE_ID)

    def test_secure_local_provisioning(self):
        self.db.touch()
        config={'allowed_file_ids':[FILE_ID],'access_token':'new-test-token'}
        with self.assertRaisesRegex(ValueError,'already exist'):
            remote.write_dropbox_credentials(self.db,config)
        result=remote.write_dropbox_credentials(self.db,config,replace=True)
        self.assertNotIn('new-test-token',json.dumps(result))
        self.assertEqual(self.config.stat().st_mode & 0o777,0o600)
        self.assertEqual(remote.dropbox_credentials(self.db,FILE_ID),config)
        self.config.unlink()
        remote.write_dropbox_credentials(self.db,config)
        self.assertEqual(self.config.stat().st_mode & 0o777,0o600)
        self.config.unlink()
        target=Path(self.folder.name)/'unrelated'
        target.write_text('preserve')
        self.config.symlink_to(target)
        with self.assertRaisesRegex(ValueError,'symlink'):
            remote.write_dropbox_credentials(self.db,config,replace=True)
        self.assertEqual(target.read_text(),'preserve')

    def test_exact_metadata_digest_and_repeat_reads(self):
        with patch.object(remote,'build_opener') as opener:
            opener.return_value.open.side_effect=lambda *_,**__: Response(BODY,self.meta)
            self.assertEqual(remote.fetch(LOCATOR,self.db),BODY)
            self.assertEqual(remote.fetch(LOCATOR,self.db),BODY)
            self.assertEqual(opener.return_value.open.call_count,2)
            request=opener.return_value.open.call_args.args[0]
            self.assertEqual(request.full_url,'https://content.dropboxapi.com/2/files/download')
            self.assertEqual(request.get_method(),'POST')
            self.assertEqual(json.loads(request.get_header('Dropbox-api-arg')),{'path':'rev:'+REV})
            self.assertEqual(request.get_header('Authorization'),'Bearer '+TOKEN)
            for field,value in (('id','id:other'),('rev','fedcba1234'),('name','Wrong.docx'),
                                ('content_hash','0'*64),('size',len(BODY)+1)):
                meta={**self.meta,field:value}
                opener.return_value.open.side_effect=lambda *_,**__: Response(BODY,meta)
                with self.assertRaisesRegex(ValueError,'source_inaccessible'):
                    remote.fetch(LOCATOR,self.db)
            opener.return_value.open.side_effect=URLError(TOKEN)
            with self.assertRaises(ValueError) as e: remote.fetch(LOCATOR,self.db)
            self.assertNotIn(TOKEN,str(e.exception))

    def test_refresh_and_constrained_destination(self):
        self.write_config({'allowed_file_ids':[FILE_ID],'refresh_token':'test-refresh',
                           'app_key':'test-app','app_secret':'test-app-secret'})
        with patch.object(remote,'build_opener') as opener:
            opener.return_value.open.side_effect=[Response(b'{"access_token":"read-token"}'),
                                                    Response(BODY,self.meta)]
            self.assertEqual(remote.fetch(LOCATOR,self.db),BODY)
            refresh,download=(call.args[0] for call in opener.return_value.open.call_args_list)
            self.assertEqual(refresh.full_url,'https://api.dropboxapi.com/oauth2/token')
            self.assertEqual(download.full_url,'https://content.dropboxapi.com/2/files/download')
            self.assertEqual(download.get_header('Authorization'),'Bearer read-token')
            self.assertIsNone(remote.NoRedirect().redirect_request(None,None,302,'',{},'https://untrusted.invalid/'))

    def test_block_hash(self):
        multi=b'a'*(4*1024*1024)+b'b'
        expected=hashlib.sha256(hashlib.sha256(multi[:-1]).digest()+hashlib.sha256(b'b').digest()).hexdigest()
        self.assertEqual(remote.dropbox_content_hash(multi),expected)
        self.assertEqual(remote.dropbox_content_hash(b''),hashlib.sha256(b'').hexdigest())

    def test_scan_explicit_modes_share_verified_provider_intake(self):
        from jitk_ladybug import Kit
        from unittest.mock import MagicMock
        from threading import RLock
        for mode in ('ingest','reference'):
            with self.subTest(mode=mode):
                kit=MagicMock()
                kit.authority='test-project'
                kit.admin=False
                kit.intake_source_keys=None
                kit.remote_meta.return_value=None
                kit.path.return_value.exists.return_value=False
                kit.remote_credential_db=self.db
                kit.remote_cache={}
                kit.scan_publish_lock=RLock()
                kit.q.return_value=[]
                kit.admit_pending.return_value=[{'status':'admitted','count':1}]
                with patch.object(remote,'acquire') as acquire:
                    access=acquire.return_value.__enter__.return_value
                    access.raw=BODY
                    access.media_type='application/vnd.openxmlformats-officedocument.wordprocessingml.document'
                    obs={'completion':'complete'}
                    access.parse.return_value=obs
                    result=Kit.scan_remote(kit,LOCATOR,mode,remote_admission=True)
                    self.assertEqual(result['source_mode'],mode)
                    acquire.assert_called_once_with(LOCATOR,self.db,authenticated=False)
                    native_id,key,version,parsed,raw=kit.admit_pending.call_args.args[0][0]
                    self.assertEqual(key,remote.locator(LOCATOR))
                    self.assertEqual(version,'sha256:'+hashlib.sha256(BODY).hexdigest())
                    self.assertEqual((parsed,raw),(obs,BODY))
                    self.assertEqual(kit.admit_pending.call_args.kwargs['references'],
                                     {native_id:LOCATOR} if mode=='reference' else {})
                    with self.assertRaises(PermissionError):
                        Kit.scan_remote(kit,LOCATOR,mode)
                    kit.remote_meta.return_value={'mode':'reference' if mode=='ingest' else 'ingest'}
                    with self.assertRaisesRegex(ValueError,'version_conflict'):
                        Kit.scan_remote(kit,LOCATOR,mode,remote_admission=True)

if __name__=='__main__':
    unittest.main()
