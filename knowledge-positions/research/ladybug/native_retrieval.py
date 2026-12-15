"""Read exact text-bearing native observations without another parser or store.

The original source digest and native observation digest are checked by Kit.
Coordinates describe the *native parser representation*, never ZIP/PDF offsets.
Existing admitted unit keys identify every returned item.
"""
import hashlib
from native_observations import decode_payload

_WORD = {
    'http://schemas.openxmlformats.org/wordprocessingml/2006/main',
    'http://purl.oclc.org/ooxml/wordprocessingml/main',
}
_DRAWING = {
    'http://schemas.openxmlformats.org/drawingml/2006/main',
    'http://purl.oclc.org/ooxml/drawingml/main',
}
_SHEET = {
    'http://schemas.openxmlformats.org/spreadsheetml/2006/main',
    'http://purl.oclc.org/ooxml/spreadsheetml/main',
}
BINARY_SUFFIXES={'.rtf','.doc','.odt','.ods','.odp','.docx','.pptx','.xlsx','.pdf','.png','.jpg','.jpeg','.gif','.webp','.bmp','.tiff'}

def native_text_units(observation, unit_key=None):
    """Yield text and exact evidence from native parser output, in source order.

    Group Word/PowerPoint paragraph runs and sheet shared/inline strings using
    their already observed parent identities. Unrecognized XML text stays an
    individual native text node. No derived identity, source copy or regex XML parser.
    """
    for row in observation['payload']:
        ordinal=row['ordinal']; kind=row['kind']
        if unit_key is not None and not unit_key.startswith(str(ordinal)+'/'):
            continue
        if kind=='office_xml':
            value=decode_payload(row)
            part=value['part']; xml=value['input'].encode('utf-8')
            by_id={node['id']:node for node in value['nodes']}
            # A caller may explicitly resolve an individual admitted text
            # node even when ranked discovery returns its paragraph parent.
            if unit_key is not None:
                target=next((n for nid,n in by_id.items() if unit_key==f'{ordinal}/xml/{nid}'),None)
                if target and target['node_type']=='Text' and isinstance(target.get('text'),str):
                    a,b=target['range']
                    if type(a) is not int or type(b) is not int or not 0<=a<b<=len(xml):
                        raise ValueError('corrupt_record')
                    yield {'kind':'office_xml_node','unit_key':unit_key,'text':target['text'],'bytes':xml[a:b],
                           'location':{'status':'known','unit':'office_xml_part_utf8_byte','basis':'native_parser_input','part':part,'ordinal':ordinal,'node_id':target['id'],'span':[a,b],'parser':observation['parser']}}
                    continue
            # Nodes arrive in native preorder. Group only named text containers.
            ancestors={}; groups={}
            for n in value['nodes']:
                nid=n['id']; parent=n['parent']; tag=n['tag']; ns=n['namespace']
                group=ancestors.get(parent)
                if (tag=='p' and ns in _WORD|_DRAWING) or (tag in ('si','is') and ns in _SHEET):
                    group=nid
                ancestors[nid]=group
                if n['node_type']!='Text' or not isinstance(n.get('text'),str) or not n['text'].strip():
                    # Preserve nonempty whitespace between text runs in a real group.
                    if n['node_type']=='Text' and group is not None and isinstance(n.get('text'),str):
                        p=by_id.get(parent,{}); pns=p.get('namespace')
                        if p.get('tag')=='t' and pns in _WORD|_DRAWING|_SHEET:
                            groups.setdefault(group,[]).append(n['text'])
                    continue
                p=by_id.get(parent,{})
                if group is not None:
                    # Do not mix formatting/metadata/field instruction text into body text.
                    if p.get('tag')=='t' and p.get('namespace') in _WORD|_DRAWING|_SHEET:
                        groups.setdefault(group,[]).append(n['text'])
                else:
                    groups[nid]=[n['text']]
            for nid,parts in groups.items():
                key=f'{ordinal}/xml/{nid}'
                if unit_key is not None and key!=unit_key: continue
                n=by_id[nid]; a,b=n['range']
                if type(a) is not int or type(b) is not int or not 0<=a<b<=len(xml):
                    raise ValueError('corrupt_record')
                text=''.join(parts)
                if not text.strip(): continue
                yield {'kind':'office_xml_node','unit_key':key,'text':text,
                       'bytes':xml[a:b],
                       'location':{'status':'known','unit':'office_xml_part_utf8_byte','basis':'native_parser_input','part':part,'ordinal':ordinal,'node_id':nid,'span':[a,b],'parser':observation['parser']}}
        elif kind in ('pdf_page_text','text','rendered_dom','document_text'):
            key=f'{ordinal}/output'
            if unit_key is not None and key!=unit_key: continue
            value=decode_payload(row)
            text=value['text'] if kind in ('pdf_page_text','document_text') else value
            if not isinstance(text,str) or not text.strip(): continue
            raw=text.encode('utf-8')
            yield {'kind':kind,'unit_key':key,'text':text,'bytes':raw,
                   'location':{'status':'known','unit':'native_output_utf8_byte','basis':'native_parser_output','ordinal':ordinal,'span':[0,len(raw)],'parser':observation['parser'],**({'page':value['page']} if kind=='pdf_page_text' else {'reader':value['reader'],'format':value['format']} if kind=='document_text' else {})}}

def evidence(unit, source_version):
    return {'source_sha256':source_version.removeprefix('sha256:'),
            'span_sha256':hashlib.sha256(unit['bytes']).hexdigest(),
            'text_sha256':hashlib.sha256(unit['text'].encode('utf-8')).hexdigest(),
            'basis':unit['location']['basis']}
