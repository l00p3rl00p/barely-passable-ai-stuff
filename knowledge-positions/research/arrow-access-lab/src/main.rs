use object_store::{ObjectStore, path::Path, http::HttpBuilder};
use futures::StreamExt;
use rand::{Rng, SeedableRng};
use rand_distr::{Beta, Distribution};
use sha2::{Sha256,Digest};
use std::time::Instant;

const SOURCES:[(&str,&str);4]=[
("https://arxiv.org","pdf/2512.24601"),
("https://arxiv.org","html/2512.24601"),
("https://huggingface.co","bert-base-uncased/resolve/main/config.json"),
("https://www.rfc-editor.org","rfc/rfc9110.txt")];

async fn trial(row:usize,col:usize,seed:u64)->Result<(usize,String),Box<dyn std::error::Error>>{
 let (base,p)=SOURCES[row];
 let store=HttpBuilder::new().with_url(base).build()?;
 let path=Path::from(p);
 let mut rng=rand::rngs::StdRng::seed_from_u64(seed);
 let meta=store.head(&path).await?;
 let n=meta.size;
 if n==0 {return Err("empty source".into())}
 let len=n.min(4096);
 let start=if col==0 {0} else {rng.gen_range(0..=n-len)};
 let end=start+len;
 let (a,transferred)=match col {
  0|1=>{let b=store.get_range(&path,start..end).await?;(b.to_vec(),b.len())},
  2=>{let mut stream=store.get(&path).await?.into_stream();let mut pos=0u64;let mut out=Vec::new();while let Some(chunk)=stream.next().await{let c=chunk?;let next=pos+c.len() as u64;if next>start && pos<end {out.extend_from_slice(&c[(start.saturating_sub(pos)) as usize..((end-pos).min(c.len() as u64)) as usize]);}pos=next;if pos>=end{break}}(out,pos as usize)},
  _=>{let ranges=[start..end];let mut b=store.get_ranges(&path,&ranges).await?;let x=b.remove(0);(x.to_vec(),x.len())}
 };
 // Independent source re-read; only fingerprint survives between observations.
 let hash=Sha256::digest(&a);let size=a.len();drop(a);
 let b=store.get_range(&path,start..end).await?;
 if size!=len as usize || hash!=Sha256::digest(&b){return Err("range length or fingerprint mismatch".into())}
 Ok((transferred+b.len(),format!("{start}..{end} sha256={hash:x}")))
}
#[tokio::main]
async fn main(){
 let mut rng=rand::rngs::StdRng::seed_from_u64(42);
 let mut counts=[[0u32;2];16];
 for i in 0..100{
 let arm=if i<64{i%16}else{(0..16).map(|j|(j,Beta::new(1.+counts[j][0] as f64,1.+counts[j][1] as f64).unwrap().sample(&mut rng))).max_by(|a,b|a.1.partial_cmp(&b.1).unwrap()).unwrap().0};
 let t=Instant::now();let result=tokio::time::timeout(std::time::Duration::from_secs(20),trial(arm/4,arm%4,rng.gen())).await;
 match result{Ok(Ok((bytes,evidence)))=>{counts[arm][0]+=1;println!("TRIAL {i} arm={arm} PASS bytes_returned={bytes} ms={} {evidence}",t.elapsed().as_millis())},other=>{counts[arm][1]+=1;println!("TRIAL {i} arm={arm} FAIL ms={} {:?}",t.elapsed().as_millis(),other)}}
 }
 for (i,c) in counts.iter().enumerate(){println!("ARM {i} pass={} fail={} posterior_mean={:.4}",c[0],c[1],(1.+c[0] as f64)/(2.+c[0] as f64+c[1] as f64));}
}
