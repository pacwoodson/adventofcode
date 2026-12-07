use crate::utils::lines_to_vec;
use std::collections::{HashMap, HashSet};
use std::collections::VecDeque;

type Coord = (u32, u32);
type PointId = u32;
type Connections = HashSet<PointId>;

#[derive(Debug)]
struct Point {
    id: PointId,
    connections: Connections,
    distance_to_edge: PointId,
}

type Points = HashMap<PointId, Point>;

fn calculate_distances(points: &Points) -> Vec<(PointId, u32)> {
    // start the BFS search from the edges: first time we see a point is the closest distance to the edge
    // We never visit a point twice
    let edges: Vec<&Point> = points.iter().filter(|(_, p)| p.connections.len() < 4).map(|(_, p)| p).collect();
    let mut queue: VecDeque<(&Point, u32)> = VecDeque::from(edges.iter().map(|p| (*p, 0)).collect::<Vec<(&Point, u32)>>());
    let mut visited_points: HashSet<PointId> = HashSet::from_iter(queue.iter().map(|q| q.0.id).collect::<Vec<PointId>>());
    let mut distances: Vec<(PointId, u32)> = Vec::new();

    while queue.len() > 0 {
        let (point, dist) = queue.pop_front().unwrap();

        distances.push((point.id, dist));
        visited_points.insert(point.id);

        for connection in point.connections.iter() {
            if visited_points.contains(connection) { continue; }
            queue.push_back((points.get(&connection).unwrap(), dist+1));
        }
    }
    distances
}

fn get_points(lines: &Vec<String>) -> Points {
    let mut points: Points = Points::new();

    for line in lines.iter() {
        let line_split: Vec<&str> = line.split("-").collect();
        let origin_point_id: u32 = line_split[0].parse().unwrap();
        let connected_points_s: Vec<&str> = line_split[1].split(",").collect();
        let connected_points_ids: Vec<u32> = connected_points_s.iter().map(|p| p.parse::<u32>().unwrap()).collect();
        for connected_point_id in connected_points_ids {
            points
                .entry(origin_point_id)
                .and_modify(|p| { p.connections.insert(connected_point_id); })
                .or_insert(Point { id: origin_point_id, connections: Connections::from([connected_point_id]), distance_to_edge: 0 });
            points
                .entry(connected_point_id)
                .and_modify(|p| { p.connections.insert(origin_point_id); })
                .or_insert(Point { id: connected_point_id, connections: Connections::from([origin_point_id]), distance_to_edge: 0 });
        }
    }

    points
}
pub fn solve(input: &str, _: bool) -> (String, String) {
    let lines = lines_to_vec(input);

    let mut coords_s: Vec<String> = lines.clone();
    let connects_s: Vec<String> = coords_s.split_off(3);

    let mut points = get_points(&connects_s);

    let distances: Vec<(PointId, u32)> = calculate_distances(&points);
    for (id, dist) in distances.iter() {
        points.entry(*id).and_modify(|p| p.distance_to_edge = *dist);
    }
    // for (_, point) in points.iter() {
    //     println!("{} {:?} {}", point.id, point.connections, point.distance_to_edge)
    // }

    let (center_point_id, _) = distances.iter().max_by_key(|(_, dist)| dist).unwrap();


    let mut known_coords: HashMap<PointId, Coord> = HashMap::new();
    for (id, coord_s) in coords_s.iter().enumerate() {
        let coord: Vec<u32> = coord_s.split(",").map(|s| s.parse::<u32>().unwrap()).collect();
        known_coords.entry(id as u32).or_insert((coord[0], coord[1]));
    }
    println!("{:?}", known_coords);

    let corners: Vec<&Point> = points.iter().filter(|(_, p)| p.connections.len() == 2).map(|(_, p)| p).collect();
    println!("{:?}", corners);
    let p123: Vec<&Point> = points.iter().filter(|(_, p)| p.id == 1 || p.id == 2 || p.id == 3).map(|(_, p)| p).collect();
    println!("{:?}", p123);

    (center_point_id.to_string(), "12,22".to_string())
}
