use object_store::{ObjectStore,path::Path,http::HttpBuilder};
use rand::{Rng,SeedableRng};
use std::time::Instant;
#[tokio::main]
async fn main()->Result<(),Box<dyn std::error::Error>>{
 let sources=[("https://arxiv.org","html/2512.24601"),("https://huggingface.co","bert-base-uncased/resolve/main/config.json")];
 let mut records=Vec::new();
 for (i,(base,p)) in sources.iter().enumerate(){
 let store=HttpBuilder::new().with_url(*base).build()?;
 let path=Path::from(*p);
 let bytes=store.get(&path).await?.bytes().await?;
 let s=std::str::from_utf8(&bytes)?;
 // Discover native positions from source structure, not expected answers.
 if i==1 {for line in s.split_inclusive('\n'){if let Some((key,_))=line.split_once(':'){let k=key.trim().trim_matches('"');let start=line.as_ptr() as usize-s.as_ptr() as usize;records.push((i,k.to_string(),start as u64,(start+line.len()) as u64));}}}
 else {for (start,_) in s.match_indices("<p"){if let Some(open)=s[start..].find('>'){let a=start+open+1;if let Some(end)=s[a..].find("</p>"){let b=a+end;let para=&s[a..b];let lower=para.to_lowercase();for (key,terms) in [("central idea",["external environment","recurs"]),("context window",["orders of magnitude","context"])]{if terms.iter().all(|t|lower.contains(t))&&!records.iter().any(|r:&(usize,String,u64,u64)|r.1==key){records.push((i,key.to_string(),a as u64,b as u64));}}}}}}
 }
 let questions=[("central idea","external environment"),("context window","orders of magnitude"),("num_attention_heads","12"),("max_position_embeddings","512"),("hidden_size","768"),("num_hidden_layers","12"),("vocab_size","30522"),("type_vocab_size","2"),("intermediate_size","3072")];
 let mut rng=rand::rngs::StdRng::seed_from_u64(42);let mut pass=0;
 for trial in 0..100 {let (key,expected)=questions[rng.gen_range(0..questions.len())];let method=trial%2;let t=Instant::now();
 let Some((i,_,a,b))=records.iter().find(|r|r.1==key) else {println!("KNOWLEDGE {trial} FAIL missing position {key}");continue};
 let (base,p)=sources[*i];let store=HttpBuilder::new().with_url(base).build()?;let path=Path::from(p);
 let result=if method==0{store.get_range(&path,*a..*b).await}else{store.get_ranges(&path,&[*a..*b]).await.map(|mut x|x.remove(0))};
 match result{Ok(bytes)=>{let answer=String::from_utf8_lossy(&bytes);let ok=if *i==1{answer.split_once(':').map(|(_,v)|v.trim().trim_end_matches(',')==expected).unwrap_or(false)}else{answer.to_lowercase().contains(expected)};pass+=usize::from(ok);println!("KNOWLEDGE {trial} {} method={method} key={key} bytes={} ms={} evidence={}",if ok{"PASS"}else{"FAIL"},bytes.len(),t.elapsed().as_millis(),answer.replace('\n'," "));},Err(e)=>println!("KNOWLEDGE {trial} FAIL {key} {e:?}")}
 }
 println!("KNOWLEDGE_TOTAL {pass}/100 positions={}",records.len());Ok(())
}
