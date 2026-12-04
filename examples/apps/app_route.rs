// T2-App: Routing auf einem kleinen Graphen. Adjazenzmatrix, BFS-Distanzen,
// erreichbare Knoten, Distanzsummen und Pfadnamen als Checksumme.
#[derive(Clone)]
struct Node {
    name: String,
    active: bool,
}

fn node_name(i: i32) -> String {
    format!("n{}", i)
}

fn build_nodes(n: i32) -> Vec<Node> {
    let base: i32 = if n < 0 { -n } else { n };
    let mut nodes: Vec<Node> = Vec::new();
    let mut i: i32 = 0;
    while i < 6 {
        let name: String = node_name(i);
        let active: bool = (i + base) % 5 != 4;
        nodes.push(Node { name: name, active: active });
        i += 1;
    }
    nodes
}

fn build_graph(n: i32) -> Vec<i32> {
    let base: i32 = if n < 0 { -n } else { n };
    let mut graph: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < 36 {
        graph.push(0);
        i += 1;
    }
    let mut a: i32 = 0;
    while a < 6 {
        let b: i32 = (a + 1 + base % 3) % 6;
        if a != b {
            graph[(a * 6 + b) as usize] = 1;
            graph[(b * 6 + a) as usize] = 1;
        }
        let c: i32 = (a * 2 + 3 + base) % 6;
        if a != c {
            graph[(a * 6 + c) as usize] = 1;
            graph[(c * 6 + a) as usize] = 1;
        }
        a += 1;
    }
    graph
}

fn bfs(graph: &Vec<i32>, nodes: &Vec<Node>, source: i32) -> Vec<i32> {
    let mut dist: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < 6 {
        dist.push(-1);
        i += 1;
    }
    let mut queue: Vec<i32> = Vec::new();
    let mut head: i32 = 0;
    if source >= 0 && source < 6 {
        let start: Node = nodes[source as usize].clone();
        if start.active {
            dist[source as usize] = 0;
            queue.push(source);
        }
    }
    while head < queue.len() as i32 {
        let u: i32 = queue[head as usize];
        head += 1;
        let mut v: i32 = 0;
        while v < 6 {
            let node: Node = nodes[v as usize].clone();
            if node.active && graph[(u * 6 + v) as usize] == 1 && dist[v as usize] < 0 {
                dist[v as usize] = dist[u as usize] + 1;
                queue.push(v);
            }
            v += 1;
        }
    }
    dist
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let nodes: Vec<Node> = build_nodes(n);
    let graph: Vec<i32> = build_graph(n);
    let source: i32 = (if n < 0 { -n } else { n }) % 6;
    let dist: Vec<i32> = bfs(&graph, &nodes, source);
    let mut reachable: i32 = 0;
    let mut dist_sum: i32 = 0;
    let mut max_dist: i32 = 0;
    let mut name_chars: i32 = 0;
    let mut active: i32 = 0;
    let mut unreachable: i32 = 0;
    let mut i: i32 = 0;
    while i < 6 {
        let node: Node = nodes[i as usize].clone();
        if node.active {
            active += 1;
        }
        name_chars += node.name.len() as i32;
        let d: i32 = dist[i as usize];
        if d >= 0 {
            reachable += 1;
            dist_sum += d;
            if d > max_dist {
                max_dist = d;
            }
        } else if node.active {
            unreachable += 1;
        }
        i += 1;
    }
    let mut edges: i32 = 0;
    let mut a: i32 = 0;
    while a < 6 {
        let mut b: i32 = a + 1;
        while b < 6 {
            if graph[(a * 6 + b) as usize] == 1 {
                edges += 1;
            }
            b += 1;
        }
        a += 1;
    }
    reachable * 100000
        + dist_sum * 10000
        + max_dist * 1000
        + unreachable * 500
        + active * 100
        + name_chars * 7
        + edges * 13
        + source * 17
        + n
}

#[no_mangle]
pub extern "C" fn test_route() -> i32 {
    if run(5) == 443252 { 0 } else { 1 }
}
