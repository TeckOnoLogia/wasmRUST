mod common;

use common::{calls, node_ok, run_in_node, SRC};

#[test]
fn compiles_and_executes_in_wasm() {
    assert!(node_ok(), "node ist erforderlich (wasm-ausfuehrung)");
    let wasm = compiler::compile(SRC).expect("compilen");
    assert_eq!(&wasm[0..4], b"\0asm");

    let info = compiler::wasmmeta::exports(&wasm).expect("exports");
    let mut names = info.func_names().to_vec();
    names.sort();
    assert_eq!(
        names,
        vec![
            "add",
            "alli64",
            "allobj",
            "alloc",
            "allstr",
            "anyenum",
            "anyf",
            "anyi64",
            "anyobj",
            "anystr",
            "ascii",
            "avg",
            "boolcomb",
            "cassign",
            "castmix",
            "cbad",
            "cblock",
            "cfield",
            "cfld",
            "chain",
            "cidx",
            "clear_bits",
            "clon",
            "clon2",
            "clos",
            "clri64",
            "clrp",
            "cls",
            "copy_e",
            "cpath",
            "cpay",
            "cpayv",
            "cunw",
            "div_or0",
            "div_or1",
            "dref",
            "eclr",
            "ecmp",
            "efld",
            "eforbrk",
            "egd",
            "ek",
            "eliflet",
            "emb",
            "emeth",
            "empty",
            "en",
            "enassign",
            "ens",
            "enums",
            "enumself",
            "eret",
            "est",
            "fact_loop",
            "fbc",
            "fcassign",
            "fcompound",
            "fec",
            "fib",
            "filte",
            "filtf",
            "filti64",
            "firstunw",
            "fldstr",
            "fldvec",
            "fmt1",
            "for_brk",
            "for_cont",
            "for_incl",
            "for_nested",
            "for_sum",
            "forbrkrange",
            "forbstr",
            "forenum",
            "forfieldcompound",
            "fori64",
            "forit",
            "forlen",
            "forrange",
            "forstr",
            "get64",
            "getenum",
            "getf",
            "gif64",
            "giff",
            "gifget",
            "gifstr",
            "glet",
            "gmap",
            "gopt",
            "gue",
            "guecap",
            "gunw",
            "half_f",
            "hyp2",
            "idxcopy",
            "idxfield",
            "ifl",
            "ifl64",
            "ifle",
            "iflet",
            "ifletnest",
            "ifletp",
            "iflexp",
            "iftup",
            "imatch",
            "imatch2",
            "imcall",
            "incl",
            "isemptyobj",
            "itera",
            "iteran",
            "iterf",
            "iterfn",
            "itinto",
            "konst",
            "konst2",
            "lastunw",
            "lbl",
            "lels",
            "lf",
            "lf64",
            "lfi64",
            "litstr",
            "loopbrk",
            "mapcount",
            "mapterm",
            "matchor",
            "mcall",
            "mcalland",
            "mcoll",
            "mcollfor",
            "mcolls",
            "me",
            "menum",
            "meth",
            "meth2",
            "methstr",
            "mfld",
            "mfld2",
            "mguard",
            "misc",
            "mitm",
            "mix2",
            "mmsel",
            "mnest",
            "mnone",
            "modbit",
            "mself",
            "mslit",
            "msom",
            "msom64",
            "mtch",
            "mtchp",
            "mutenum",
            "mutf",
            "mutp",
            "mutpushstr",
            "muts",
            "muts2",
            "mutst",
            "nestmatch",
            "nst",
            "nstpat",
            "nstpat2",
            "oenone",
            "oes",
            "oest",
            "oexp",
            "oexp64",
            "ofis",
            "ofld",
            "ofld2",
            "ofth",
            "oi64",
            "oif",
            "oif2",
            "oif64",
            "oiff",
            "oiflet",
            "omap64",
            "ome",
            "omsnone",
            "optfmap",
            "optl",
            "optmapelse",
            "optmapis",
            "optn",
            "optp",
            "optr",
            "opts",
            "optstriflet",
            "optt",
            "optu",
            "optv",
            "oq",
            "or_arm",
            "otail",
            "otup",
            "otv",
            "otvn",
            "ovfel",
            "ovvar",
            "pick",
            "pick_e",
            "pos1",
            "posn",
            "push64",
            "refp",
            "refs",
            "restup",
            "reviter",
            "rnamed",
            "rret",
            "rstr",
            "rstru",
            "rtest",
            "rvec",
            "sassign",
            "sclr",
            "scmp",
            "sfld",
            "sfldlen",
            "sfvec",
            "shadstr",
            "shortc",
            "shortc2",
            "slen",
            "slicen",
            "slit",
            "sparam",
            "sparam2",
            "sret",
            "sslice",
            "st",
            "sti64",
            "strfieldassign",
            "strfld",
            "strneq",
            "structenum",
            "structf",
            "structri64",
            "structself",
            "strvar",
            "sum_upto",
            "sumf",
            "supd",
            "sv",
            "svfield",
            "svs",
            "svstruct",
            "swp",
            "tos",
            "tup",
            "tup2",
            "tupm",
            "tupsc",
            "tupstr",
            "usetup",
            "vcf",
            "vclear",
            "vcn",
            "vecfread",
            "vecn",
            "vecpushwhile",
            "vecread",
            "vecsread",
            "vextgrow",
            "vf",
            "vfarg",
            "vfield",
            "vgf",
            "vgrow",
            "vgs",
            "vlit",
            "vprm",
            "vret",
            "vretc",
            "vsassign",
            "vsf",
            "vsi",
            "vsret",
            "vstr",
            "vsum",
            "vtup",
            "vwrap",
            "wbind",
            "whileand",
            "whilelen",
            "wl64",
            "wlc",
            "wlet",
            "wls",
            "wtu",
            "x_enum64",
            "x_firstlast",
            "x_forlen",
            "x_guard",
            "x_iflet",
            "x_matches",
            "x_mutvec",
            "x_optfmap",
            "x_optstr",
            "x_strenum",
            "x_strfld",
            "x_veccomp",
            "x_vecread",
            "x_vecsum",
            "x_whilelet",
            "y_anyall",
            "y_clear",
            "y_consteval",
            "y_enumvec",
            "y_f64struct",
            "y_foreachstr",
            "y_loop",
            "y_matchers",
            "y_matchstr",
            "y_mutstr",
            "y_strslice",
            "y_structvec",
            "y_supd",
            "y_swap",
            "y_tup",
            "z_clear_struct",
            "z_enum_field_match",
            "z_enum_u8",
            "z_for_incl",
            "z_get_else",
            "z_opt_enum_field",
            "z_opt_enum_if",
            "z_opt_f64_if",
            "z_opt_string_is_some",
            "z_option_tuple_while",
            "z_shortcircuit",
            "z_string_neq",
            "z_vec_f64_assign",
            "z_vec_string_push",
            "z_vec_tuple_any",
            "zz01",
            "zz02",
            "zz03",
            "zz04",
            "zz05",
            "zz06",
            "zz07",
            "zz08",
            "zz09",
            "zz10",
            "zz11",
            "zz12",
            "zz13",
            "zz14",
            "zz15",
            "zz16",
            "zz17",
            "zz18",
            "zz19",
            "zz20",
            "zz21",
            "zz22",
            "zz23",
            "zz24",
            "zz25",
            "zz26",
            "zz27",
            "zz28",
            "zz29",
            "zz30",
            "zz31",
            "zz32",
            "zz33",
            "zz34",
            "zz35",
            "zz36",
            "zz37",
            "zz38",
            "zz39",
            "zz40",
            "zz41",
            "zz42",
            "zz43",
            "zz44",
            "zz45",
            "zz46",
            "zz47",
            "zz48",
            "zz49",
            "zz50",
            "zz51",
            "zz52",
            "zz53",
            "zz54",
            "zz55",
            "zz56",
            "zz57",
            "zz58",
            "zz59",
            "zz60",
            "zz61",
            "zz62",
            "zz63",
            "zz64",
            "zz65",
            "zz66",
            "zz67",
            "zz68",
            "zz69",
            "zz70",
            "zz71",
            "zz72",
            "zz73",
            "zz74",
            "zz75",
            "zz76",
            "zz77",
            "zz78",
            "zz79",
            "zz80",
            "zz81",
            "zz82",
            "zz83",
            "zz84",
            "zz85",
            "zz86",
            "zz87",
            "zz88",
            "zz89",
            "zz90",
            "zz91",
            "zz92",
            "zz93",
            "zz94",
            "zz95",
            "zz96",
        ]
    );
    let dir = std::env::temp_dir().join("wasmrustwasm_codegen_run");
    std::fs::create_dir_all(&dir).unwrap();
    let stdout = run_in_node(&dir, &wasm, &calls());
    println!("{}", stdout);

    let has = |line: &str| stdout.lines().any(|l| l.starts_with(line));
    assert!(has("add=42"), "stdout: {stdout}");
    assert!(has("fib=55"), "stdout: {stdout}");
    assert!(has("fact=2432902008176640000"), "stdout: {stdout}");
    assert!(has("avg=5.5"), "stdout: {stdout}");
    assert!(
        has(&format!("sum={}", 10000 * (10000 + 1) / 2)),
        "stdout: {stdout}"
    );
    assert!(has("pick=100/0"), "stdout: {stdout}");
    assert!(has("bits=240"), "stdout: {stdout}");
    assert!(has("half=10.8"), "stdout: {stdout}");
    assert!(has(&format!("st={}", 3 * 10 + 4 * 4)), "stdout: {stdout}");
    assert!(has("hyp2=25"), "stdout: {stdout}");
    assert!(has("pick_e=42/500"), "stdout: {stdout}");
    assert!(has("pos1=11/19"), "stdout: {stdout}");
    assert!(has("posn=42"), "stdout: {stdout}");
    assert!(has("otail=7/3/-100"), "stdout: {stdout}");
    assert!(has("copy_e=7"), "stdout: {stdout}");
    assert!(has("for_sum=45"), "stdout: {stdout}");
    assert!(has("for_cont=25"), "stdout: {stdout}");
    assert!(has("for_brk=10"), "stdout: {stdout}");
    assert!(has("for_nested=10"), "stdout: {stdout}");
    assert!(has("mix2=51"), "stdout: {stdout}");
    assert!(has("konst=42"), "stdout: {stdout}");
    assert!(has(&format!("konst2={}", 16 * 1024 * 1024 - 60)), "stdout: {stdout}");
    assert!(has("vsum=33"), "stdout: {stdout}");
    assert!(has("iftup=56/0"), "stdout: {stdout}");
    assert!(has("gifstr=1/0"), "stdout: {stdout}");
    assert!(has("forenum=14"), "stdout: {stdout}");
    assert!(has("anyenum=1"), "stdout: {stdout}");
    assert!(has("mutst=9"), "stdout: {stdout}");
    assert!(has("anystr=1"), "stdout: {stdout}");
    assert!(has("allstr=1"), "stdout: {stdout}");
    assert!(has("getenum=1/0"), "stdout: {stdout}");
    assert!(has("gue=12/10"), "stdout: {stdout}");
    assert!(has("muts=1"), "stdout: {stdout}");
    assert!(has("enums=34"), "stdout: {stdout}");
    assert!(has("ens=4"), "stdout: {stdout}");
    assert!(has("gmap=12/10"), "stdout: {stdout}");
    assert!(has("mguard=7/20/0"), "stdout: {stdout}");
    assert!(has("cunw=8"), "stdout: {stdout}");
    assert!(has("muts2=1"), "stdout: {stdout}");
    assert!(has("mutf=38"), "stdout: {stdout}");
    assert!(has("clrp=3"), "stdout: {stdout}");
    assert!(has("fbc=4"), "stdout: {stdout}");
    assert!(has("wtu=8"), "stdout: {stdout}");
    assert!(has("wls=6"), "stdout: {stdout}");
    assert!(has("oq=7/-1"), "stdout: {stdout}");
    assert!(has("msom=1"), "stdout: {stdout}");
    assert!(has("vsassign=1"), "stdout: {stdout}");
    assert!(has("fec=4"), "stdout: {stdout}");
    assert!(has("fcassign=11"), "stdout: {stdout}");
    assert!(has("mcollfor=12"), "stdout: {stdout}");
    assert!(has("sumf=43"), "stdout: {stdout}");
    assert!(has("push64=9000000003"), "stdout: {stdout}");
    assert!(has("mutenum=5"), "stdout: {stdout}");
    assert!(has("mapcount=6"), "stdout: {stdout}");
    assert!(has("idxcopy=9"), "stdout: {stdout}");
    assert!(has("forlen=9"), "stdout: {stdout}");
    assert!(has("whilelen=9"), "stdout: {stdout}");
    assert!(has("allobj=1"), "stdout: {stdout}");
    assert!(has("oi64=8"), "stdout: {stdout}");
    assert!(has("vecread=6"), "stdout: {stdout}");
    assert!(has("matchor=1"), "stdout: {stdout}");
    assert!(has("anyobj=1"), "stdout: {stdout}");
    assert!(has("enassign=5"), "stdout: {stdout}");
    assert!(has("vecsread=74"), "stdout: {stdout}");
    assert!(has("filte=5"), "stdout: {stdout}");
    assert!(has("mnone=1"), "stdout: {stdout}");
    assert!(has("omap64=15"), "stdout: {stdout}");
    assert!(has("isemptyobj=1"), "stdout: {stdout}");
    assert!(has("fldvec=8"), "stdout: {stdout}");
    assert!(has("fldstr=1"), "stdout: {stdout}");
    assert!(has("oes=1"), "stdout: {stdout}");
    assert!(has("sfvec=1"), "stdout: {stdout}");
    assert!(has("anyi64=1"), "stdout: {stdout}");
    assert!(has("oif64=10/-1"), "stdout: {stdout}");
    assert!(has("oiff=20/-1"), "stdout: {stdout}");
    assert!(has("get64=12/10"), "stdout: {stdout}");
    assert!(has("getf=23/21"), "stdout: {stdout}");
    assert!(has("vecfread=28"), "stdout: {stdout}");
    assert!(has("sti64=8000000003"), "stdout: {stdout}");
    assert!(has("clri64=3"), "stdout: {stdout}");
    assert!(has("ifl64=5/0"), "stdout: {stdout}");
    assert!(has("wl64=3"), "stdout: {stdout}");
    assert!(has("msom64=1"), "stdout: {stdout}");
    assert!(has("swp=76"), "stdout: {stdout}");
    assert!(has("ovvar=4"), "stdout: {stdout}");
    assert!(has("oest=1"), "stdout: {stdout}");
    assert!(has("eclr=1"), "stdout: {stdout}");
    assert!(has("fori64=4000000004"), "stdout: {stdout}");
    assert!(has("oexp=12"), "stdout: {stdout}");
    assert!(has("ovfel=7"), "stdout: {stdout}");
    assert!(has("filti64=5"), "stdout: {stdout}");
    assert!(has("sclr=1"), "stdout: {stdout}");
    assert!(has("ofth=28"), "stdout: {stdout}");
    assert!(has("iflexp=15/-1"), "stdout: {stdout}");
    assert!(has("guecap=8"), "stdout: {stdout}");
    assert!(has("ome=5"), "stdout: {stdout}");
    assert!(has("anyf=1"), "stdout: {stdout}");
    assert!(has("fcompound=18"), "stdout: {stdout}");
    assert!(has("alli64=1"), "stdout: {stdout}");
    assert!(has("incl=9"), "stdout: {stdout}");
    assert!(has("oiflet=6/0"), "stdout: {stdout}");
    assert!(has("filtf=5"), "stdout: {stdout}");
    assert!(has("menum=2"), "stdout: {stdout}");
    assert!(has("gif64=11/0"), "stdout: {stdout}");
    assert!(has("giff=15/0"), "stdout: {stdout}");
    assert!(has("mslit=1"), "stdout: {stdout}");
    assert!(has("forbstr=4"), "stdout: {stdout}");
    assert!(has("structri64=7000000001"), "stdout: {stdout}");
    assert!(has("wlc=1"), "stdout: {stdout}");
    assert!(has("omsnone=12"), "stdout: {stdout}");
    assert!(has("strneq=1"), "stdout: {stdout}");
    assert!(has("eforbrk=4"), "stdout: {stdout}");
    assert!(has("mapterm=11"), "stdout: {stdout}");
    assert!(has("lf=7394"), "stdout: {stdout}");
    assert!(has("lastunw=11"), "stdout: {stdout}");
    assert!(has("vsf=28"), "stdout: {stdout}");
    assert!(has("vsi=9000000003"), "stdout: {stdout}");
    assert!(has("ofis=1"), "stdout: {stdout}");
    assert!(has("svstruct=25"), "stdout: {stdout}");
    assert!(has("forbrkrange=6"), "stdout: {stdout}");
    assert!(has("optstriflet=1"), "stdout: {stdout}");
    assert!(has("firstunw=9"), "stdout: {stdout}");
    assert!(has("oexp64=9000000003"), "stdout: {stdout}");
    assert!(has("otv=34"), "stdout: {stdout}");
    assert!(has("otvn=7"), "stdout: {stdout}");
    assert!(has("lf64=28"), "stdout: {stdout}");
    assert!(has("lfi64=9"), "stdout: {stdout}");
    assert!(has("optmapis=1"), "stdout: {stdout}");
    assert!(has("loopbrk=6"), "stdout: {stdout}");
    assert!(has("structf=29"), "stdout: {stdout}");
    assert!(has("strvar=1"), "stdout: {stdout}");
    assert!(has("forrange=13"), "stdout: {stdout}");
    assert!(has("optmapelse=11"), "stdout: {stdout}");
    assert!(has("oenone=1"), "stdout: {stdout}");
    assert!(has("boolcomb=1/0/1"), "stdout: {stdout}");
    assert!(has("whileand=6"), "stdout: {stdout}");
    assert!(has("castmix=15"), "stdout: {stdout}");
    assert!(has("modbit=7"), "stdout: {stdout}");
    assert!(has("structenum=5"), "stdout: {stdout}");
    assert!(has("optfmap=33"), "stdout: {stdout}");
    assert!(has("vecpushwhile=7"), "stdout: {stdout}");
    assert!(has("strfieldassign=1"), "stdout: {stdout}");
    assert!(has("forfieldcompound=7"), "stdout: {stdout}");
    assert!(has("supd=95"), "stdout: {stdout}");
    assert!(has("vtup=4"), "stdout: {stdout}");
    assert!(has("vwrap=14"), "stdout: {stdout}");
    assert!(has("vf=5"), "stdout: {stdout}");
    assert!(has("div=2/0/3/0"), "stdout: {stdout}");
    assert!(has("cls=1/2/3/0"), "stdout: {stdout}");
    assert!(has("clos=24/107"), "stdout: {stdout}");
    assert!(has("me=42/-1"), "stdout: {stdout}");
    assert!(has("or_arm=10/20/10"), "stdout: {stdout}");
    assert!(has("otup=56/0"), "stdout: {stdout}");
    assert!(has("en=0/10"), "stdout: {stdout}");
    assert!(has("scmp=3/4/5"), "stdout: {stdout}");
    assert!(has("slit=7/0"), "stdout: {stdout}");
    assert!(has("cfld=15/25"), "stdout: {stdout}");
    assert!(has("cpay=10/11"), "stdout: {stdout}");
    assert!(has("cpayv=20/21"), "stdout: {stdout}");
    assert!(has("cbad=5"), "stdout: {stdout}");
    assert!(has("nst=17/0/1009"), "stdout: {stdout}");
    assert!(has("nstpat=1/9"), "stdout: {stdout}");
    assert!(has("refp=21"), "stdout: {stdout}");
    assert!(has("refs=11/1"), "stdout: {stdout}");
    assert!(has("sfld=2/1/6"), "stdout: {stdout}");
    assert!(has("vstr=11/12"), "stdout: {stdout}");
    assert!(has("rret=8/16"), "stdout: {stdout}");
    assert!(has("vret=9/3"), "stdout: {stdout}");
    assert!(has("eret=13/5"), "stdout: {stdout}");
    assert!(has("est=7/0"), "stdout: {stdout}");
    assert!(has("emb=7/2"), "stdout: {stdout}");
    assert!(has("opts=7/0"), "stdout: {stdout}");
    assert!(has("optl=111"), "stdout: {stdout}");
    assert!(has("optt=1016"), "stdout: {stdout}");
    assert!(has("optr=7/0"), "stdout: {stdout}");
    assert!(has("optp=11116"), "stdout: {stdout}");
    assert!(has("ofld=111114"), "stdout: {stdout}");
    assert!(has("ofld2=1117"), "stdout: {stdout}");
    assert!(has("oif=7/0"), "stdout: {stdout}");
    assert!(has("oif2=3/0"), "stdout: {stdout}");
    assert!(has("chain=5/6"), "stdout: {stdout}");
    assert!(has("mself=33"), "stdout: {stdout}");
    assert!(has("tupm=30/10/20"), "stdout: {stdout}");
    assert!(has("ascii=1101/1110/11110/0"), "stdout: {stdout}");
    assert!(has("sslice=1/2/3"), "stdout: {stdout}");
    assert!(has("ifl=0/6"), "stdout: {stdout}");
    assert!(has("fmt1=7"), "stdout: {stdout}");
    assert!(has("sv=15"), "stdout: {stdout}");
    assert!(has("svs=103"), "stdout: {stdout}");
    assert!(has("ek=1/2/3"), "stdout: {stdout}");
    assert!(has("lbl=1/2/3"), "stdout: {stdout}");
    assert!(has("lels=10/100"), "stdout: {stdout}");
    assert!(has("vcn=8"), "stdout: {stdout}");
    assert!(has("vecn=17"), "stdout: {stdout}");
    assert!(has("vcf=10"), "stdout: {stdout}");
    assert!(has("vprm=8"), "stdout: {stdout}");
    assert!(has("vretc=14"), "stdout: {stdout}");
    assert!(has("sparam=210"), "stdout: {stdout}");
    assert!(has("cassign=7"), "stdout: {stdout}");
    assert!(has("cfield=16"), "stdout: {stdout}");
    assert!(has("cidx=14"), "stdout: {stdout}");
    assert!(has("ecmp=10/20"), "stdout: {stdout}");
    assert!(has("efld=7/8"), "stdout: {stdout}");
    assert!(has("dref=3/0"), "stdout: {stdout}");
    assert!(has("slen=5/1"), "stdout: {stdout}");
    assert!(has("empty=7"), "stdout: {stdout}");
    assert!(has("sret=1/0"), "stdout: {stdout}");
    assert!(has("sassign=1/0"), "stdout: {stdout}");
    assert!(has("rstru=10"), "stdout: {stdout}");
    assert!(has("rvec=1,6,0/0,0,2"), "stdout: {stdout}");
    assert!(has("rstr=1,1,0/0,0,3"), "stdout: {stdout}");
    assert!(has("rnamed=1,3,0/0,0,4"), "stdout: {stdout}");
    assert!(has("iflet=5/6"), "stdout: {stdout}");
    assert!(has("ifletp=13/0"), "stdout: {stdout}");
    assert!(has("vsret=3"), "stdout: {stdout}");
    assert!(has("meth=56"), "stdout: {stdout}");
    assert!(has("emeth=9/0"), "stdout: {stdout}");
    assert!(has("meth2=51"), "stdout: {stdout}");
    assert!(has("vfield=24"), "stdout: {stdout}");
    assert!(has("vfarg=7"), "stdout: {stdout}");
    assert!(has("svfield=15/11"), "stdout: {stdout}");
    assert!(has("imatch=10/20/30/30/99"), "stdout: {stdout}");
    assert!(has("imcall=10/20/30"), "stdout: {stdout}");
    assert!(has("imatch2=1/2"), "stdout: {stdout}");
    assert!(has("itera=1016"), "stdout: {stdout}");
    assert!(has("iteran=113"), "stdout: {stdout}");
    assert!(has("iterf=6"), "stdout: {stdout}");
    assert!(has("iterfn=5"), "stdout: {stdout}");
    assert!(has("itinto=5"), "stdout: {stdout}");
    assert!(has("mtch=2/1/1"), "stdout: {stdout}");
    assert!(has("mitm=7/5/0"), "stdout: {stdout}");
    assert!(has("mmsel=1/0"), "stdout: {stdout}");
    assert!(has("mnest=7/0"), "stdout: {stdout}");
    assert!(has("mcall=40/6/0"), "stdout: {stdout}");
    assert!(has("mcoll=15"), "stdout: {stdout}");
    assert!(has("mcolls=26"), "stdout: {stdout}");
    assert!(has("mtchp=3/0"), "stdout: {stdout}");
    assert!(has("mutp=261"), "stdout: {stdout}");
    assert!(has("rtest=1,6,0/0,0,1"), "stdout: {stdout}");
    assert!(has("restup=1,10,110,0/0,0,0,5"), "stdout: {stdout}");
    assert!(has("usetup=1,110,0/0,0,9"), "stdout: {stdout}");
    assert!(has("cblock=5"), "stdout: {stdout}");
    assert!(has("mfld=7/3"), "stdout: {stdout}");
    assert!(has("mfld2=10/20"), "stdout: {stdout}");
    assert!(has("sfldlen=3"), "stdout: {stdout}");
    assert!(has("wlet=3/1"), "stdout: {stdout}");
    assert!(has("wbind=2"), "stdout: {stdout}");
    assert!(has("vclear=1"), "stdout: {stdout}");
    assert!(has("for_incl=15"), "stdout: {stdout}");
    assert!(has("forit=50"), "stdout: {stdout}");
    assert!(has("glet=7/0/0"), "stdout: {stdout}");
    assert!(has("gifget=18/0"), "stdout: {stdout}");
    assert!(has("forstr=114"), "stdout: {stdout}");
    assert!(has("gopt=14/107"), "stdout: {stdout}");
    assert!(has("gunw=11"), "stdout: {stdout}");
    assert!(has("clon=11"), "stdout: {stdout}");
    assert!(has("shortc=0/1/0"), "stdout: {stdout}");
    assert!(has("shortc2=1/1/0"), "stdout: {stdout}");
    assert!(has("vgrow=15"), "stdout: {stdout}");
    assert!(has("vgs=4"), "stdout: {stdout}");
    assert!(has("methstr=5"), "stdout: {stdout}");
    assert!(has("optn=7"), "stdout: {stdout}");
    assert!(has("optu=10"), "stdout: {stdout}");
    assert!(has("optv=26/100"), "stdout: {stdout}");
    assert!(has("litstr=5"), "stdout: {stdout}");
    assert!(has("misc=7"), "stdout: {stdout}");
    assert!(has("ifle=1/3"), "stdout: {stdout}");
    assert!(has("strfld=7"), "stdout: {stdout}");
    assert!(has("cpath=4/1"), "stdout: {stdout}");
    assert!(has("slice=7"), "stdout: {stdout}");
    assert!(has("sparam2=7"), "stdout: {stdout}");
    assert!(has("clon2=3/2"), "stdout: {stdout}");
    assert!(has("vgf=20"), "stdout: {stdout}");
    assert!(has("tos=11"), "stdout: {stdout}");
    assert!(has("tup=337/902"), "stdout: {stdout}");
    assert!(has("tup2=5/-3"), "stdout: {stdout}");
    assert!(has("tupsc=10/20/30/40"), "stdout: {stdout}");
    assert!(has("x_enum64=15"), "stdout: {stdout}");
    assert!(has("x_firstlast=13"), "stdout: {stdout}");
    assert!(has("x_forlen=6"), "stdout: {stdout}");
    assert!(has("x_guard=100"), "stdout: {stdout}");
    assert!(has("x_iflet=6"), "stdout: {stdout}");
    assert!(has("x_matches=12"), "stdout: {stdout}");
    assert!(has("x_mutvec=9"), "stdout: {stdout}");
    assert!(has("x_optfmap=12"), "stdout: {stdout}");
    assert!(has("x_optstr=2"), "stdout: {stdout}");
    assert!(has("x_strfld=6"), "stdout: {stdout}");
    assert!(has("x_strenum=2"), "stdout: {stdout}");
    assert!(has("x_veccomp=36"), "stdout: {stdout}");
    assert!(has("x_vecread=7"), "stdout: {stdout}");
    assert!(has("x_vecsum=10"), "stdout: {stdout}");
    assert!(has("x_whilelet=4"), "stdout: {stdout}");
    assert!(has("y_anyall=11"), "stdout: {stdout}");
    assert!(has("y_clear=11"), "stdout: {stdout}");
    assert!(has("y_consteval=7"), "stdout: {stdout}");
    assert!(has("y_enumvec=4"), "stdout: {stdout}");
    assert!(has("y_f64struct=5"), "stdout: {stdout}");
    assert!(has("y_foreachstr=4"), "stdout: {stdout}");
    assert!(has("y_loop=5"), "stdout: {stdout}");
    assert!(has("y_matchers=1"), "stdout: {stdout}");
    assert!(has("y_matchstr=5"), "stdout: {stdout}");
    assert!(has("y_mutstr=4"), "stdout: {stdout}");
    assert!(has("y_strslice=4"), "stdout: {stdout}");
    assert!(has("y_structvec=4"), "stdout: {stdout}");
    assert!(has("y_supd=93"), "stdout: {stdout}");
    assert!(has("y_swap=43"), "stdout: {stdout}");
    assert!(has("y_tup=45"), "stdout: {stdout}");
    assert!(has("z_clear_struct=1"), "stdout: {stdout}");
    assert!(has("z_enum_field_match=7"), "stdout: {stdout}");
    assert!(has("z_enum_u8=7"), "stdout: {stdout}");
    assert!(has("z_for_incl=10"), "stdout: {stdout}");
    assert!(has("z_get_else=4"), "stdout: {stdout}");
    assert!(has("z_opt_enum_field=4"), "stdout: {stdout}");
    assert!(has("z_opt_enum_if=4"), "stdout: {stdout}");
    assert!(has("z_opt_f64_if=3"), "stdout: {stdout}");
    assert!(has("z_opt_string_is_some=2"), "stdout: {stdout}");
    assert!(has("z_option_tuple_while=8"), "stdout: {stdout}");
    assert!(has("z_shortcircuit=1"), "stdout: {stdout}");
    assert!(has("z_string_neq=1"), "stdout: {stdout}");
    assert!(has("z_vec_f64_assign=5"), "stdout: {stdout}");
    assert!(has("z_vec_string_push=6"), "stdout: {stdout}");
    assert!(has("z_vec_tuple_any=1"), "stdout: {stdout}");
    assert!(has("nestmatch=5"), "stdout: {stdout}");
    assert!(has("idxfield=7"), "stdout: {stdout}");
    assert!(has("eliflet=5"), "stdout: {stdout}");
    assert!(has("ifletnest=7/0"), "stdout: {stdout}");
    assert!(has("vlit=32"), "stdout: {stdout}");
    assert!(has("egd=2/3"), "stdout: {stdout}");
    assert!(has("zz01=20"), "stdout: {stdout}");
    assert!(has("zz02=3.0"), "stdout: {stdout}");
    assert!(has("zz03=9"), "stdout: {stdout}");
    assert!(has("zz04=2"), "stdout: {stdout}");
    assert!(has("zz05=5"), "stdout: {stdout}");
    assert!(has("zz06=3"), "stdout: {stdout}");
    assert!(has("zz07=10/20/30"), "stdout: {stdout}");
    assert!(has("zz08=5"), "stdout: {stdout}");
    assert!(has("zz09=1/2/3/4"), "stdout: {stdout}");
    assert!(has("zz10=1/1/0"), "stdout: {stdout}");
    assert!(has("zz11=301"), "stdout: {stdout}");
    assert!(has("zz12=4"), "stdout: {stdout}");
    assert!(has("zz13=1/2"), "stdout: {stdout}");
    assert!(has("zz14=4"), "stdout: {stdout}");
    assert!(has("zz15=7"), "stdout: {stdout}");
    assert!(has("zz16=6/-1"), "stdout: {stdout}");
    assert!(has("zz17=10"), "stdout: {stdout}");
    assert!(has("zz18=11"), "stdout: {stdout}");
    assert!(has("zz19=5"), "stdout: {stdout}");
    assert!(has("zz20=7"), "stdout: {stdout}");
    assert!(has("zz21=8.0"), "stdout: {stdout}");
    assert!(has("zz22=6"), "stdout: {stdout}");
    assert!(has("zz23=4"), "stdout: {stdout}");
    assert!(has("zz24=6"), "stdout: {stdout}");
    assert!(has("zz25=7"), "stdout: {stdout}");
    assert!(has("zz26=7"), "stdout: {stdout}");
    assert!(has("zz27=10"), "stdout: {stdout}");
    assert!(has("zz28=4"), "stdout: {stdout}");
    assert!(has("zz29=4"), "stdout: {stdout}");
    assert!(has("zz30=43"), "stdout: {stdout}");
    assert!(has("zz31=7/0"), "stdout: {stdout}");
    assert!(has("zz32=13"), "stdout: {stdout}");
    assert!(has("zz33=5"), "stdout: {stdout}");
    assert!(has("zz34=27"), "stdout: {stdout}");
    assert!(has("zz35=4"), "stdout: {stdout}");
    assert!(has("zz36=3.5"), "stdout: {stdout}");
    assert!(has("zz37=11"), "stdout: {stdout}");
    assert!(has("zz38=3"), "stdout: {stdout}");
    assert!(has("zz39=1"), "stdout: {stdout}");
    assert!(has("zz40=3"), "stdout: {stdout}");
    assert!(has("zz41=14"), "stdout: {stdout}");
    assert!(has("zz42=8"), "stdout: {stdout}");
    assert!(has("zz43=5"), "stdout: {stdout}");
    assert!(has("zz44=1/2"), "stdout: {stdout}");
    assert!(has("zz45=6"), "stdout: {stdout}");
    assert!(has("zz46=6"), "stdout: {stdout}");
    assert!(has("zz47=6"), "stdout: {stdout}");
    assert!(has("zz48=6"), "stdout: {stdout}");
    assert!(has("zz49=8"), "stdout: {stdout}");
    assert!(has("zz50=4"), "stdout: {stdout}");
    assert!(has("zz51=7"), "stdout: {stdout}");
    assert!(has("zz52=7.5"), "stdout: {stdout}");
    assert!(has("zz53=31"), "stdout: {stdout}");
    assert!(has("zz54=6"), "stdout: {stdout}");
    assert!(has("zz55=7"), "stdout: {stdout}");
    assert!(has("zz56=23"), "stdout: {stdout}");
    assert!(has("zz57=10"), "stdout: {stdout}");
    assert!(has("zz58=4"), "stdout: {stdout}");
    assert!(has("zz59=4"), "stdout: {stdout}");
    assert!(has("zz60=7"), "stdout: {stdout}");
    assert!(has("zz61=7/0"), "stdout: {stdout}");
    assert!(has("zz62=9/0"), "stdout: {stdout}");
    assert!(has("zz63=4"), "stdout: {stdout}");
    assert!(has("zz64=5"), "stdout: {stdout}");
    assert!(has("zz65=7"), "stdout: {stdout}");
    assert!(has("zz66=3"), "stdout: {stdout}");
    assert!(has("zz67=4"), "stdout: {stdout}");
    assert!(has("zz68=1"), "stdout: {stdout}");
    assert!(has("zz69=6"), "stdout: {stdout}");
    assert!(has("zz70=11"), "stdout: {stdout}");
    assert!(has("zz71=44"), "stdout: {stdout}");
    assert!(has("zz72=2.5"), "stdout: {stdout}");
    assert!(has("zz73=1"), "stdout: {stdout}");
    assert!(has("zz74=1"), "stdout: {stdout}");
    assert!(has("zz75=20"), "stdout: {stdout}");
    assert!(has("zz76=5"), "stdout: {stdout}");
    assert!(has("zz77=4"), "stdout: {stdout}");
    assert!(has("zz78=1"), "stdout: {stdout}");
    assert!(has("zz79=6"), "stdout: {stdout}");
    assert!(has("zz80=4014"), "stdout: {stdout}");
    assert!(has("zz81=5"), "stdout: {stdout}");
    assert!(has("zz82=2.0"), "stdout: {stdout}");
    assert!(has("zz83=4"), "stdout: {stdout}");
    assert!(has("zz84=4"), "stdout: {stdout}");
    assert!(has("zz85=1"), "stdout: {stdout}");
    assert!(has("zz86=4"), "stdout: {stdout}");
    assert!(has("zz87=2.0"), "stdout: {stdout}");
    assert!(has("zz88=4"), "stdout: {stdout}");
    assert!(has("zz89=12"), "stdout: {stdout}");
    assert!(has("zz90=25"), "stdout: {stdout}");
    assert!(has("zz91=124/116"), "stdout: {stdout}");
    assert!(has("zz92=41/160/24"), "stdout: {stdout}");
    assert!(has("zz93=4476/9/-11"), "stdout: {stdout}");
    assert!(has("zz94=12/2"), "stdout: {stdout}");
    assert!(has("zz95=5"), "stdout: {stdout}");
    assert!(has("zz96=7/-1"), "stdout: {stdout}");
    assert!(has("vextgrow=44/11"), "stdout: {stdout}");
    assert!(has("shadstr=3/2"), "stdout: {stdout}");
    assert!(has("enumself=7"), "stdout: {stdout}");
    assert!(has("structself=12"), "stdout: {stdout}");
    assert!(has("mcalland=5"), "stdout: {stdout}");
    assert!(has("mutpushstr=2/1"), "stdout: {stdout}");
    assert!(has("reviter=21"), "stdout: {stdout}");
    assert!(has("tupstr=111"), "stdout: {stdout}");
    assert!(has("alloc_ok=true/true/true"), "stdout: {stdout}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn lehnt_nicht_teilmenge_ab() {
    assert!(compiler::compile("struct X;").is_err());
    assert!(compiler::compile("fn a(n: i32) -> i32 { let x: i32 = n; }").is_err());
    let e = compiler::compile("fn a() -> i32 { 1 + }").unwrap_err();
    assert_eq!(e.phase, compiler::PHASE_PARSE);    let e = compiler::compile("fn a() -> bool { 1 + 2 }").unwrap_err();
    assert_eq!(e.phase, compiler::PHASE_TYPECHECK);
    let e = compiler::compile("#[wasm_bindgen]\nfn a() -> i32 { 1 }").unwrap_err();
    assert_eq!(e.phase, compiler::PHASE_PARSE);
    let e = compiler::compile("fn alloc(n: i32) -> i32 { n }").unwrap_err();
    assert_eq!(e.phase, compiler::PHASE_TYPECHECK);
    assert!(e.msg.contains("'alloc'"));
    let e = compiler::compile("enum A { X(i32) }\nenum B { Y(A) }\nfn a(n: i32) -> i32 { 1 }")
        .is_ok();
    assert!(e, "stufe-2-payload (unit-only mehrgliedrig) muss jetzt erlaubt sein");
    let e = compiler::compile("struct S { v: i32 }\nenum A { X(i32) }\nstruct T { a: A }\nfn a() -> i32 { 1 }");
    assert!(e.is_ok(), "struct-feld mit payload-enum muss jetzt (layout) erlaubt sein");
    let e = compiler::compile("enum A { X }\nenum B { Y(String) }\nfn a() -> i32 { 1 }");
    assert!(e.is_ok(), "string-payload-enum muss jetzt erlaubt sein");
    let e = compiler::compile("enum B { Y(Q) }\nfn a() -> i32 { 1 }").unwrap_err();
    assert_eq!(e.phase, compiler::PHASE_PARSE);
    assert!(e.msg.contains("unbekannter typ 'Q'"), "msg: {}", e.msg);
    let e = compiler::compile(
        "fn a() -> i32 { let v: Vec<String> = Vec<String>::with_cap(1); let n: i32 = v[0] + 1; return n; }",
    )
    .unwrap_err();
    assert!(e.msg.contains("str-index"), "msg: {}", e.msg);
    let e = compiler::compile("fn a(p: &mut i32) -> i32 { p += 1; return p; }\nfn b() -> i32 { let mut z = 1; return a(&mut z); }");
    assert!(e.is_ok(), "&mut param/argument jetzt erlaubt: {:?}", e.err());
    let e = compiler::compile("fn a() -> String { 1 }").unwrap_err();
    assert_eq!(e.phase, compiler::PHASE_TYPECHECK);
    let e = compiler::compile("fn a(n: i32) -> i32 { let mut x = n; x += \"s\"; x }").unwrap_err();
    assert_eq!(e.phase, compiler::PHASE_TYPECHECK);
    let e = compiler::compile("fn a(k: i32) -> i32 { if let 3 = k { return 1; } 0 }").unwrap_err();
    assert_eq!(e.phase, compiler::PHASE_PARSE);
    let e = compiler::compile(
        "enum E { A, B }\nfn a() -> i32 { let e: E = E::A; if e == E::A { return 1; } 0 }",
    );
    assert!(e.is_ok(), "enum-vergleich soll erlaubt sein");
    let e = compiler::compile(
        "struct S { x: i32 }\nimpl S { fn inc(&mut self) -> i32 { self.x } }\nfn a() -> i32 { 0 }",
    );
    assert!(e.is_ok(), "&mut self soll jetzt (skalar-rückgabe) erlaubt sein");
    let e = compiler::compile(
        "struct S { x: i32 }\nfn a() -> i32 { let s: S = S { x: 1 }; s.nope() }",
    )
    .unwrap_err();
    assert!(e.msg.contains("nicht gefunden"), "msg: {}", e.msg);
}
