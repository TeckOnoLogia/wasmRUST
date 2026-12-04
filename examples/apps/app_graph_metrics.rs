// T2-App: Graph-Kennzahlen auf einem gewichteten 7-Knoten-Graphen:
// Grad, Dichte, BFS-Distanzen, Zusammenhangskomponenten, Durchmesser und
// Knotennamen als Checksumme.
const N: i32 = 7;

fn add_edge(g: &mut Vec<i32>, a: i32, b: i32, w: i32) {
    if a != b {
        g[(a * N + b) as usize] = w;
        g[(b * N + a) as usize] = w;
    }
}

fn build_graph(base: i32) -> Vec<i32> {
    let mut g: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < N * N {
        g.push(0);
        i += 1;
    }
    let mut a: i32 = 0;
    while a < N {
        let b: i32 = (a + 1 + base % 3) % N;
        let c: i32 = (a * 2 + 3 + base) % N;
        add_edge(&mut g, a, b, 1 + (a + b + base) % 5);
        add_edge(&mut g, a, c, 1 + (a * 2 + c + base) % 4);
        a += 1;
    }
    g
}

fn bfs(g: &Vec<i32>, source: i32) -> Vec<i32> {
    let mut dist: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < N {
        dist.push(-1);
        i += 1;
    }
    if source < 0 || source >= N {
        return dist;
    }
    let mut queue: Vec<i32> = Vec::new();
    let mut head: i32 = 0;
    dist[source as usize] = 0;
    queue.push(source);
    while head < queue.len() as i32 {
        let u: i32 = queue[head as usize];
        head += 1;
        let mut v: i32 = 0;
        while v < N {
            if g[(u * N + v) as usize] > 0 && dist[v as usize] < 0 {
                dist[v as usize] = dist[u as usize] + 1;
                queue.push(v);
            }
            v += 1;
        }
    }
    dist
}

fn components(g: &Vec<i32>) -> i32 {
    let mut seen: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < N {
        seen.push(0);
        i += 1;
    }
    let mut count: i32 = 0;
    let mut s: i32 = 0;
    while s < N {
        if seen[s as usize] == 0 {
            count += 1;
            let dist: Vec<i32> = bfs(g, s);
            let mut j: i32 = 0;
            while j < N {
                if dist[j as usize] >= 0 {
                    seen[j as usize] = 1;
                }
                j += 1;
            }
        }
        s += 1;
    }
    count
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let g: Vec<i32> = build_graph(base);
    let source: i32 = base % N;
    let dist: Vec<i32> = bfs(&g, source);
    let mut names: Vec<String> = Vec::new();
    let mut name_chars: i32 = 0;
    let mut i: i32 = 0;
    while i < N {
        let name: String = format!("g{}", i);
        name_chars += name.len() as i32;
        names.push(name);
        i += 1;
    }
    let mut edges: i32 = 0;
    let mut weight_sum: i32 = 0;
    let mut degree_sum: i32 = 0;
    let mut max_degree: i32 = 0;
    let mut isolated: i32 = 0;
    let mut a: i32 = 0;
    while a < N {
        let mut degree: i32 = 0;
        let mut b: i32 = 0;
        while b < N {
            let w: i32 = g[(a * N + b) as usize];
            if w > 0 {
                degree += 1;
                weight_sum += w;
            }
            b += 1;
        }
        degree_sum += degree;
        if degree > max_degree {
            max_degree = degree;
        }
        if degree == 0 {
            isolated += 1;
        }
        edges += degree;
        a += 1;
    }
    edges = edges / 2;
    let weight_half: i32 = weight_sum / 2;
    let mut reachable: i32 = 0;
    let mut dist_sum: i32 = 0;
    let mut max_dist: i32 = 0;
    i = 0;
    while i < N {
        let d: i32 = dist[i as usize];
        if d >= 0 {
            reachable += 1;
            dist_sum += d;
            if d > max_dist {
                max_dist = d;
            }
        }
        i += 1;
    }
    let mut diameter: i32 = 0;
    i = 0;
    while i < N {
        let d: Vec<i32> = bfs(&g, i);
        let mut j: i32 = 0;
        while j < N {
            if d[j as usize] > diameter {
                diameter = d[j as usize];
            }
            j += 1;
        }
        i += 1;
    }
    let comps: i32 = components(&g);
    let pairs: i32 = N * (N - 1) / 2;
    let density: i32 = if pairs > 0 { edges * 1000 / pairs } else { 0 };
    N * 1000000
        + edges * 100000
        + weight_half * 100
        + degree_sum * 10
        + comps * 10000
        + reachable * 1000
        + dist_sum * 7
        + diameter * 13
        + isolated * 17
        + density * 19
        + name_chars * 23
        + max_degree * 29
        + source * 31
        + n
}

#[no_mangle]
pub extern "C" fn test_graph_metrics() -> i32 {
    if run(5) == 8131644 { 0 } else { 1 }
}
