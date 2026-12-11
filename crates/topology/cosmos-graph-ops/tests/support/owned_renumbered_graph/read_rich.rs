//! 旧09G与新公共终止入口共用的手写丰富图读取期望。
use cosmos_foundation::CancellationToken;
use cosmos_graph_checker::DirectedRenumberedGraphResult;
pub fn assert_rich(value:&DirectedRenumberedGraphResult){
    let reader=value.reader(CancellationToken::empty()).unwrap();let source=reader.source();assert_eq!(reader.originals().len(),4);
    let vf=[30,10,40,20];let vp=[None,Some(0),Some(77),Some(u64::MAX)];let ef=[101,103,100,102];let ep=[None,Some(8),Some(u64::MAX),Some(0)];
    let sources=[3,0,1,1];let targets=[3,1,3,3];let pv=[2,0,3,1];let pe=[1,3,0,2];let ev=[2,3,1,0];let ve=[Some(1),Some(2),Some(3),None];
    let vo:[&[u64];4]=[&[0],&[2,1],&[2,2],&[]];let eo:[&[u64];4]=[&[1,0],&[],&[],&[1]];let csr:[&[u64];4]=[&[1],&[2,3],&[],&[0]];
    for i in 0..4{let v=source.vertex_domain().position(i as u64).unwrap();let e=source.edge_domain().position(i as u64).unwrap();
        assert_eq!(reader.vertex_full(v).unwrap(),vf[i]);assert_eq!(reader.vertex_partial(v).unwrap(),vp[i]);assert_eq!(reader.edge_full(e).unwrap(),ef[i]);assert_eq!(reader.edge_partial(e).unwrap(),ep[i]);
        assert_eq!(source.vertex_domain().resolve(source.edge_source(e).unwrap()).unwrap(),sources[i]);assert_eq!(source.vertex_domain().resolve(source.edge_target(e).unwrap()).unwrap(),targets[i]);
        assert_eq!(reader.old_vertex_ordinal(v).unwrap(),pv[i]);assert_eq!(reader.old_edge_ordinal(e).unwrap(),pe[i]);
        assert_eq!(source.vertex_domain().resolve(reader.new_vertex_from_old_ordinal(pv[i]).unwrap()).unwrap(),i as u64);assert_eq!(source.edge_domain().resolve(reader.new_edge_from_old_ordinal(pe[i]).unwrap()).unwrap(),i as u64);
        assert_eq!(source.vertex_domain().resolve(reader.edge_vertex_reference(e).unwrap()).unwrap(),ev[i]);
        assert_eq!(reader.vertex_edge_reference(v).unwrap().map(|p|source.edge_domain().resolve(p).unwrap()),ve[i]);
        assert_eq!(reader.vertex_origin_count(v).unwrap(),vo[i].len() as u64);assert_eq!(reader.edge_origin_count(e).unwrap(),eo[i].len() as u64);assert_eq!(reader.out_edge_count(v).unwrap(),csr[i].len() as u64);
        for(j,&expected)in vo[i].iter().enumerate(){assert_eq!(reader.originals().resolve(reader.vertex_origin_at(v,j as u64).unwrap()).unwrap(),expected);}
        for(j,&expected)in eo[i].iter().enumerate(){assert_eq!(reader.originals().resolve(reader.edge_origin_at(e,j as u64).unwrap()).unwrap(),expected);}
        for(j,&expected)in csr[i].iter().enumerate(){assert_eq!(source.edge_domain().resolve(reader.out_edge_at(v,j as u64).unwrap()).unwrap(),expected);}
    }
}
