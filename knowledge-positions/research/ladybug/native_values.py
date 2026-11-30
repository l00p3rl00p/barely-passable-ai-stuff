"""Lossless target-native value crosswalk for heterogeneous supplied fields.

A preorder list of typed native structs preserves object keys, list order,
null, scalar type and arbitrary nesting without serialized text containers.
Only the shared extractor and public wire formats use their established codecs.
"""
import pyarrow as pa

VALUE_TYPE=pa.list_(pa.struct([
    ('parent',pa.int64()),('field',pa.string()),('tag',pa.string()),('owner',pa.int64()),
    ('text',pa.string()),('integer',pa.int64()),('real',pa.float64()),('flag',pa.bool_())]))
VALUE_DDL='STRUCT(parent INT64, field STRING, tag STRING, owner INT64, text STRING, integer INT64, real DOUBLE, flag BOOL)[]'

def encode(value,source_text=None):
    rows=[]
    def visit(v,parent,field,path=(),owner=-1):
        i=len(rows)
        row=dict(parent=parent,field=field,tag='',owner=owner,text='',integer=0,real=0.,flag=False)
        rows.append(row)
        if v is None: row['tag']='null'
        elif isinstance(v,bool): row.update(tag='bool',flag=v)
        elif isinstance(v,int):
            if -(2**63)<=v<2**63: row.update(tag='int',integer=v)
            else: row.update(tag='bigint',text=str(v))
        elif isinstance(v,float): row.update(tag='real',real=v)
        elif isinstance(v,str):
            # Literal source-derived payload uses its exact existing native text,
            # never a second copy. Short structural strings remain typed literals.
            offset=source_text.find(v) if source_text is not None and v and (len(v)>=16 or field in ('Text','text','Code','Html','InlineHtml','payload','dest_url','title')) else -1
            if offset>=0: row.update(tag='source_span',integer=offset,real=float(len(v)))
            else: row.update(tag='string',text=v)
        elif isinstance(v,dict):
            row['tag']='object'
            for k,x in v.items():
                if not isinstance(k,str): raise ValueError('non-string native field')
                visit(x,i,k,path+(k,),i if len(path)==2 and path[0]=='findings' and k in ('explanation','structured_delta') else owner)
        elif isinstance(v,list):
            row['tag']='list'
            for j,x in enumerate(v): visit(x,i,'',path+(j,),owner)
        else: raise TypeError('unsupported native value: '+type(v).__name__)
    visit(value,-1,'')
    return rows

def decode(rows,source_text=None):
    if not rows: raise ValueError('missing native value')
    values=[]
    for i,r in enumerate(rows):
        kind=r['tag']
        if kind=='object': v={}
        elif kind=='list': v=[]
        elif kind=='null': v=None
        elif kind=='bool': v=r['flag']
        elif kind=='int': v=r['integer']
        elif kind=='bigint': v=int(r['text'])
        elif kind=='real': v=r['real']
        elif kind=='string': v=r['text']
        elif kind=='source_span':
            a=r['integer']; b=a+int(r['real'])
            if source_text is None or not 0<=a<=b<=len(source_text): raise ValueError('invalid source reference')
            v=source_text[a:b]
        else: raise ValueError('invalid native value tag')
        p=r['parent']
        if i==0:
            if p!=-1: raise ValueError('invalid native root')
        elif not 0<=p<i: raise ValueError('invalid native parent')
        else:
            parent=values[p]
            if isinstance(parent,dict):
                if r['field'] in parent: raise ValueError('duplicate native field')
                parent[r['field']]=v
            elif isinstance(parent,list): parent.append(v)
            else: raise ValueError('invalid native container')
        values.append(v)
    return values[0]

def nullable(rows):
    return decode(rows) if rows is not None else {}
