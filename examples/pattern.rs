//! Wildcard pattern matching (ASCII, no variable bindings).
fn matches(p:&[u8], w:&[u8])->bool {
    let mut prev=vec![false;w.len()+1];prev[0]=true;
    for &t in p {
        let mut cur=vec![false;w.len()+1];cur[0]=prev[0]&&t==b'*';
        for (i,&c) in w.iter().enumerate(){
            let j=i+1;
            cur[j]=if t==b'*'{prev[j]||cur[j-1]}else{prev[j-1]&&(t==b'?'||t==c)};
        }
        prev=cur;
    }
    prev[w.len()]
}

fn oracle(p:&[u8],w:&[u8])->bool{
    let k=p.iter().filter(|&&t|t==b'*').count();
    let base=w.len()+1;
    for mut code in 0..base.pow(k as u32){
        let lens:Vec<_>=(0..k).map(|_|{let d=code%base;code/=base;d}).collect();
        if lens.iter().sum::<usize>()+p.len()-k!=w.len(){continue;}
        let mut i=0;
        let mut it=lens.into_iter();
        if p.iter().all(|&t|{
            if t==b'*'{i+=it.next().unwrap();true}
            else{let found=t==b'?'||t==w[i];i+=1;found}
        }){return true;}
    }
    false
}

fn samples(alphabet:&[u8])->Vec<Vec<u8>>{
    let base=alphabet.len();
    (0..=5u32).flat_map(|n|(0..base.pow(n)).map(move |mut code|{
        (0..n).map(|_|{let d=code%base;code/=base;alphabet[d]}).collect()
    })).collect()
}

fn check()->usize{
    let words=samples(b"ab");
    let mut count=0;
    for p in samples(b"ab?*"){for w in &words{
        assert_eq!(matches(&p,w),oracle(&p,w));count+=1;
    }}
    count
}

fn main(){
    println!("pattern/word pairs: {}",check());
    println!("a*?b with aabb: {}",matches(b"a*?b",b"aabb"));
    println!("a*?b with ab: {}",matches(b"a*?b",b"ab"));
}

#[test]
fn complete_small_alphabets(){assert_eq!(check(),85995);}
