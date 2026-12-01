"""Regression of the installer verdict; live provider acceptance is separate."""
import hashlib
import sys
from pathlib import Path
from types import SimpleNamespace
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from install_probe import retrieval_message


def response(outcome, *, complete, hits=(), searched=15, considered=19, errors=(), is_error=False):
    return SimpleNamespace(is_error=is_error, structured_content={
        'outcome': outcome, 'errors': list(errors),
        'data': {'results': list(hits), 'coverage': {'complete': complete,
            'sources_searched': searched, 'sources_considered': considered,
            'limitations': [] if complete else ['source_changed']}}})


def rejected(result):
    try:
        retrieval_message(result)
    except RuntimeError:
        return
    raise AssertionError('Unverified retrieval accepted')


def test_install_verdict():
    raw = 'original UTF-8 evidence — installation'
    hit = {'currency': 'exact', 'evidence': {'text': raw, 'byte_span': [10, 10 + len(raw.encode())],
        'span_sha256': hashlib.sha256(raw.encode()).hexdigest()}}
    assert 'verified' in retrieval_message(response('completed', complete=True, searched=0, considered=0))
    message = retrieval_message(response('partial', complete=False, hits=[hit] * 6))
    assert 'PARTIAL' in message and '15/19' in message and '6 exact excerpts' in message and 'NOT verified' in message
    assert raw not in message
    native={'currency':'exact','source':{'version':'sha256:'+'a'*64},'evidence':{'text':raw,
        'native_span':{'basis':'native_parser_input','span':[4,100]},'basis':'native_parser_input',
        'text_range_utf8_byte':[0,len(raw.encode())],'excerpt_sha256':hashlib.sha256(raw.encode()).hexdigest(),
        'source_sha256':'a'*64,'span_sha256':'b'*64,'text_sha256':'c'*64}}
    assert 'PARTIAL' in retrieval_message(response('partial',complete=False,hits=[native]))
    rejected(response('partial',complete=False,hits=[dict(native,evidence=dict(native['evidence'],excerpt_sha256='bad'))]))
    rejected(response('partial', complete=False, hits=[]))
    rejected(response('partial', complete=False, hits=[dict(hit, currency='source_changed')]))
    rejected(response('partial', complete=False, hits=[dict(hit, evidence=dict(hit['evidence'], span_sha256='bad'))]))
    rejected(response('partial', complete=True, hits=[hit]))
    rejected(response('partial', complete=False, hits=[hit], searched=0))
    rejected(response('failed', complete=False, hits=[hit]))
    rejected(response('unknown', complete=False, hits=[hit]))
    rejected(response('partial', complete=False, hits=[hit], errors=[{'code': 'failed'}]))
    rejected(response('completed', complete=True, is_error=True))
    rejected(SimpleNamespace(is_error=False, structured_content=None))


if __name__ == '__main__':
    test_install_verdict()
    print('Installer verdict assertions passed.')
