use std::{cell::Cell, rc::Rc};

struct Cluster {
    id: usize,
    count: Cell<usize>,
    parent: Cell<Option<Rc<Cluster>>>,
}

impl Cluster {
    fn new(from: &mut Vec<Rc<Self>>) -> Rc<Self> {
        let ret = Rc::new(Self {
            id: from.len(),
            count: Cell::new(1),
            parent: Cell::new(None),
        });
        from.push(ret.clone());
        ret
    }
    fn with_children(from: &mut Vec<Rc<Self>>, child1: Rc<Self>, child2: Rc<Self>) -> Rc<Self> {
        let ret = Cluster::new(from);
        ret.count.set(child1.count.get() + child2.count.get());
        child1.parent.set(Some(ret.clone()));
        child2.parent.set(Some(ret.clone()));
        ret
    }
    fn root(self: &Rc<Self>) -> Rc<Self> {
        match self.parent.take() {
            Some(parent) => {
                self.parent.set(Some(parent.clone()));
                parent.root()
            }
            None => self.clone(),
        }
    }
    fn is_root(&self) -> bool {
        let parent = self.parent.take();
        let is_root = parent.is_none();
        self.parent.set(parent);
        is_root
    }
}

pub fn day8() {
    let mut clusters = Vec::new();
    let boxes: Vec<_> = include_str!("input/8.txt")
        .split('\n')
        .filter_map(|line| {
            (!line.is_empty()).then(|| {
                let mut parts = line.split(',');
                let x = parts.next().unwrap().parse::<f32>().unwrap();
                let y = parts.next().unwrap().parse::<f32>().unwrap();
                let z = parts.next().unwrap().parse::<f32>().unwrap();
                ((x, y, z), Cluster::new(&mut clusters))
            })
        })
        .collect();

    let mut distances = Vec::with_capacity(boxes.len() * boxes.len());
    for i in 0..boxes.len() {
        for j in 0..i {
            let dx = boxes[i].0.0 - boxes[j].0.0;
            let dy = boxes[i].0.1 - boxes[j].0.1;
            let dz = boxes[i].0.2 - boxes[j].0.2;
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            distances.push((&boxes[i], &boxes[j], dist));
        }
    }
    distances.sort_by(|d0, d1| d0.2.partial_cmp(&d1.2).unwrap());

    for merge in &distances[0..1000] {
        let root1 = merge.0.1.root();
        let root2 = merge.1.1.root();

        if root1.id != root2.id {
            Cluster::with_children(&mut clusters, root1, root2);
        }
    }

    clusters.sort_by_key(|cl| cl.count.get());
    clusters.reverse();

    let task1 = clusters
        .iter()
        .filter(|cl| cl.is_root())
        .map(|cl| cl.count.get())
        .take(3)
        .product::<usize>();

    let task2 = distances
        .iter()
        .filter_map(|merge| {
            let root1 = merge.0.1.root();
            let root2 = merge.1.1.root();

            if root1.id != root2.id {
                let new_root = Cluster::with_children(&mut clusters, root1, root2);
                if new_root.count.get() == boxes.len() {
                    return Some(merge.0.0.0 as u64 * merge.1.0.0 as u64);
                }
            }
            return None;
        })
        .next()
        .unwrap();

    println!("[day  8.1]: {}", task1);
    println!("[day  8.2]: {}", task2);
}
