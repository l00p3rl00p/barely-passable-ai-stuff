// Temporary: asks the engine the questions that decide the server's shape. UNPROVEN.
use lbug::{Connection, Database, LogicalType as T, SystemConfig, Value as V};

fn run(c: &Connection, q: &str, params: Vec<(&str, V)>) {
    let ro = c.prepare(q).map(|p| p.is_read_only().to_string());
    let out = c.prepare(q).and_then(|mut p| c.execute(&mut p, params));
    match out {
        Ok(mut r) => {
            let types = r.get_column_data_types();
            let rows: Vec<String> = r.by_ref().take(4).map(|x| format!("{:?}", x.map(|v| v.iter().map(ToString::to_string).collect::<Vec<_>>()))).collect();
            println!("OK ro={ro:?} {q}\n     {types:?} {rows:?}");
        }
        Err(e) => println!("ERR ro={ro:?} {q}\n     {e}"),
    }
}

fn direct(c: &Connection, q: &str) {
    match c.query(q) {
        Ok(r) => println!("QUERY OK {q} -> {:?} {}", r.get_column_names(), r.get_num_tuples()),
        Err(e) => println!("QUERY ERR {q} -> {e}"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = Database::new("/tmp/probe.lbdb", SystemConfig::default())?;
    let c = Connection::new(&db)?;
    direct(&c, "CREATE NODE TABLE T(id STRING PRIMARY KEY, n INT64, u UINT64, d DATE, ts TIMESTAMP, v FLOAT[3], l STRING[], m MAP(STRING,INT64), s STRUCT(a INT64, b STRING), j STRING)");
    let row = |f: Vec<(&str, V)>| V::Struct(f.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
    let st = T::Struct { fields: vec![("id".into(), T::String), ("n".into(), T::Int64), ("d".into(), T::String), ("v".into(), T::List { child_type: Box::new(T::Double) })] };
    let rows = V::List(st, vec![
        row(vec![("id", V::String("a".into())), ("n", V::Int64(i64::MAX)), ("d", V::String("2026-12-29".into())), ("v", V::List(T::Double, vec![V::Double(0.5), V::Double(1.0), V::Double(2.0)]))]),
        row(vec![("id", V::String("b".into())), ("n", V::Null(T::Int64)), ("d", V::Null(T::String)), ("v", V::Null(T::List { child_type: Box::new(T::Double) }))]),
    ]);
    run(&c, "UNWIND $rows AS r CREATE (:T {id: r.id, n: r.n, d: r.d, v: r.v})", vec![("rows", rows)]);
    run(&c, "MATCH (t:T) RETURN t.id, t.n, t.d, t.v ORDER BY t.id", vec![]);
    run(&c, "MATCH (t:T {id:'a'}) SET t.ts = $ts, t.l = $l, t.u = $u, t.d = date($d)", vec![("ts", V::String("2026-12-29 01:02:03".into())), ("l", V::List(T::Any, vec![])), ("u", V::UInt64(u64::MAX)), ("d", V::String("2020-01-02".into()))]);
    run(&c, "MATCH (t:T {id:'a'}) SET t.l = $l, t.ts = timestamp($ts)", vec![("l", V::List(T::String, vec![])), ("ts", V::String("2026-12-29T01:02:03.5Z".into()))]);
    run(&c, "RETURN $a, $b, $c, $d", vec![("a", V::Null(T::Any)), ("b", V::List(T::Any, vec![])), ("c", V::List(T::Any, vec![V::Null(T::Any)])), ("d", V::Struct(vec![]))]);
    run(&c, "UNWIND $rows AS r RETURN r.x, r", vec![("rows", V::List(T::Struct { fields: vec![("x".into(), T::Any)] }, vec![row(vec![("x", V::Null(T::Any))])]))]);
    run(&c, "UNWIND $rows AS r RETURN r", vec![("rows", V::List(T::Any, vec![]))]);
    run(&c, "MATCH (t:T {id:'a'}) SET t.m = map($k, $w), t.s = $s", vec![("k", V::List(T::String, vec![V::String("x".into())])), ("w", V::List(T::Int64, vec![V::Int64(1)])), ("s", row(vec![("b", V::String("q".into())), ("a", V::Int64(1))]))]);
    run(&c, "MATCH (t:T {id:'a'}) RETURN t, t.m, t.s, t.u, t.ts", vec![]);
    run(&c, "MATCH (t:T) RETURN t.id, t.id LIMIT 1", vec![]);
    run(&c, "RETURN 1; RETURN 2", vec![]);
    direct(&c, "RETURN 1; RETURN nope");
    for q in ["CHECKPOINT", "COPY (MATCH (t:T) RETURN t.id) TO '/tmp/probe-out.csv'", "EXPORT DATABASE '/tmp/probe-export'", "INSTALL fts", "LOAD EXTENSION fts", "INSTALL json", "BEGIN TRANSACTION", "ROLLBACK", "CALL threads=2", "CALL show_tables() RETURN *", "CALL table_info('T') RETURN *", "CALL storage_info('T') RETURN count(*)", "CALL db_version() RETURN *", "ANALYZE", "CALL stats_info('T') RETURN *", "ATTACH '/tmp/other' AS o (dbtype lbug)", "USE o", "CREATE MACRO f(x) AS x", "CREATE SEQUENCE sq", "CALL show_indexes() RETURN *"] {
        run(&c, q, vec![]);
    }
    direct(&c, "LOAD EXTENSION fts");
    for q in ["CALL CREATE_FTS_INDEX('T','ft',['j'])", "CALL QUERY_FTS_INDEX('T','ft','x') RETURN node.id, score", "CALL DROP_FTS_INDEX('T','ft')"] {
        run(&c, q, vec![]);
        direct(&c, q);
    }
    direct(&c, "CALL CREATE_FTS_INDEX('T','bad',['nothing'])");
    direct(&c, "INSTALL vector");
    direct(&c, "LOAD EXTENSION vector");
    run(&c, "CALL CREATE_VECTOR_INDEX('T','vi','v')", vec![]);
    direct(&c, "CALL CREATE_VECTOR_INDEX('T','vi','v')");
    run(&c, "CALL QUERY_VECTOR_INDEX('T','vi',$q,1) RETURN node.id, distance", vec![("q", V::List(T::Double, vec![V::Double(1.0), V::Double(1.0), V::Double(1.0)]))]);
    // failure inside a transaction, and two writers
    direct(&c, "BEGIN TRANSACTION");
    direct(&c, "CREATE (:T {id:'tx'})");
    direct(&c, "CREATE (:T {id:'a'})");
    direct(&c, "ROLLBACK");
    run(&c, "MATCH (t:T {id:'tx'}) RETURN count(*)", vec![]);
    let other = Connection::new(&db)?;
    direct(&c, "BEGIN TRANSACTION");
    direct(&c, "CREATE (:T {id:'w1'})");
    let t = std::time::Instant::now();
    direct(&other, "BEGIN TRANSACTION");
    direct(&other, "CREATE (:T {id:'w2'})");
    direct(&other, "CHECKPOINT");
    println!("second writer answered after {:?}", t.elapsed());
    direct(&other, "ROLLBACK");
    direct(&c, "COMMIT");
    // time limit and interrupt
    let slow = "UNWIND range(1,100000) AS a UNWIND range(1,100000) AS b RETURN count(a*b)";
    c.set_query_timeout(300);
    let t = std::time::Instant::now();
    run(&c, slow, vec![]);
    println!("timeout after {:?}", t.elapsed());
    c.set_query_timeout(0);
    let t = std::time::Instant::now();
    std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(500));
            println!("interrupt {:?}", c.interrupt().is_ok());
        });
        direct(&c, slow);
    });
    println!("interrupted after {:?}", t.elapsed());
    Ok(())
}
