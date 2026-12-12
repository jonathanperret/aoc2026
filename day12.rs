use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::BinaryHeap;
use std::fs::read_to_string;

type Coord = (i64, i64);

#[derive(Debug, Clone)]
struct RecRoom {
    width: i64,
    height: i64,
    cells: BTreeMap<Coord, char>,
}

#[derive(Debug, Clone)]
struct MundaneRoom {
    width: i64,
    height: i64,
    cells: BTreeSet<Coord>,
}

#[derive(Debug, Clone)]
struct Rooms {
    width: i64,
    height: i64,
    rec_rooms: BTreeMap<char, RecRoom>,
    mundane_rooms: BTreeMap<char, MundaneRoom>,
}

type RoomRoutes = BTreeMap<(Coord, Coord), i64>;

#[derive(Debug, Clone)]
struct RoutedRoom {
    width: i64,
    height: i64,
    routes: RoomRoutes,
}

#[derive(Debug, Clone)]
struct RoutedRooms {
    width: i64,
    height: i64,
    rooms: BTreeMap<char, RoutedRoom>,
}

fn main() {
    let sample = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;
    let sample_part1 = part1(&sample);
    println!("sample part1: {sample_part1}");
    assert_eq!(sample_part1, 19472200);
    println!("\n==============================\n");

    let input = read_to_string("day12.txt").unwrap();

    let input_part1 = part1(&input);
    println!("part1={:?}", input_part1);
    assert_eq!(input_part1, 975593185626494);
}

fn parse(input: &str) -> Rooms {
    let mut width = 0;
    let mut height = 0;
    let mut rec_rooms = BTreeMap::<char, RecRoom>::new();
    let mut mundane_rooms = BTreeMap::<char, MundaneRoom>::new();
    for block in input.split("\n\n\n") {
        let [name_block, rec_block, mundane_block] = block.split("\n\n").collect::<Vec<_>>()[..]
        else {
            panic!()
        };
        let ['R', 'o', 'o', 'm', ' ', '"', name, '"', ':'] =
            name_block.chars().collect::<Vec<_>>()[..]
        else {
            panic!()
        };
        height = rec_block.lines().count() as i64;
        width = rec_block.lines().next().unwrap().chars().count() as i64;
        let rec_cells = rec_block
            .lines()
            .enumerate()
            .flat_map(|(row, line)| {
                line.chars()
                    .enumerate()
                    .map(move |(col, c)| ((row as i64, col as i64), c))
            })
            .collect::<BTreeMap<_, _>>();
        rec_rooms.insert(
            name,
            RecRoom {
                width,
                height,
                cells: rec_cells,
            },
        );
        let mundane_cells = mundane_block
            .lines()
            .enumerate()
            .flat_map(|(row, line)| {
                line.chars().enumerate().filter_map(move |(col, c)| {
                    if c == '.' {
                        Some((row as i64, col as i64))
                    } else {
                        None
                    }
                })
            })
            .collect::<BTreeSet<_>>();
        mundane_rooms.insert(
            name,
            MundaneRoom {
                width,
                height,
                cells: mundane_cells,
            },
        );
    }
    Rooms {
        width,
        height,
        rec_rooms,
        mundane_rooms,
    }
}

impl MundaneRoom {
    fn route(&self) -> RoutedRoom {
        let mut routes = RoomRoutes::new();
        for &start_pos @ (row, col) in self.cells.iter() {
            for n @ (nrow, ncol) in [
                (row + 1, col),
                (row - 1, col),
                (row, col + 1),
                (row, col - 1),
            ] {
                if self.cells.contains(&n)
                    || nrow < 0
                    || ncol < 0
                    || nrow >= self.height
                    || ncol >= self.width
                {
                    routes.insert((start_pos, n), 1);
                }
            }
        }
        RoutedRoom {
            width: self.width,
            height: self.height,
            routes: routes,
        }
    }
}

static COORD_MIN: Coord = (i64::MIN, i64::MIN);
static COORD_MAX: Coord = (i64::MAX, i64::MAX);

fn coord_add((x1, y1): Coord, (x2, y2): Coord) -> Coord {
    (x1 + x2, y1 + y2)
}

impl RoutedRoom {
    fn doors(&self) -> BTreeSet<Coord> {
        self.routes
            .keys()
            .filter_map(|&(start @ (row, col), _)| {
                if row == 0 || row == self.height - 1 || col == 0 || col == self.width - 1 {
                    Some(start)
                } else {
                    None
                }
            })
            .collect::<BTreeSet<Coord>>()
    }

    fn optimize_routes(&mut self) {
        let source_routes = &self.routes;
        let mut routes = RoomRoutes::new();
        let doors = self.doors();

        for &start_pos in doors.iter() {
            let mut queue = BinaryHeap::<(i64, Coord)>::new();

            queue.push((0, start_pos));

            let mut dist = BTreeMap::<Coord, i64>::new();
            dist.insert(start_pos, 0);

            while let Some((_, u)) = queue.pop() {
                let dist_u = dist[&u];
                let edges = source_routes.range((u, COORD_MIN)..(u, COORD_MAX));
                for ((_, v), &cost) in edges {
                    let alt = dist_u.saturating_add(cost);
                    if let &dist_v = dist.get(v).unwrap_or(&i64::MAX)
                        && alt < dist_v
                    {
                        dist.insert(*v, alt);
                        queue.push((-alt, *v));
                    }
                }
            }

            for (end_pos @ (row, col), cost) in dist {
                // keep only exits, avoiding immediate exits
                if cost > 1 && (row < 0 || col < 0 || row >= self.height || col >= self.width) {
                    routes.insert((start_pos, end_pos), cost);
                }
            }
        }
        self.routes = routes;
    }

    fn show_reach(&self) {
        let mut reach_map = BTreeMap::<Coord, BTreeMap<Coord, i64>>::new();
        for ((src, dest), cost) in self.routes.iter() {
            reach_map
                .entry(*src)
                .or_insert(BTreeMap::new())
                .insert(*dest, *cost);
        }
        for (src, dests) in reach_map {
            println!("{src:?} reaches: {dests:?}");
        }
    }
}

impl RecRoom {
    fn expand(&self, routed_rooms: &RoutedRooms) -> RoutedRoom {
        let mut new_routes = RoomRoutes::new();
        for ((row, col), source_room_name) in self.cells.iter() {
            let new_row = row * routed_rooms.height;
            let new_col = col * routed_rooms.width;
            let offset = (new_row, new_col);
            // println!("{row},{col} -> {new_row},{new_col}");
            let source_routed_room = &routed_rooms.rooms[source_room_name];
            let source_routes = &source_routed_room.routes;
            for (&(src, dest), &cost) in source_routes.iter() {
                let offset_src = coord_add(src, offset);
                let offset_dest = coord_add(dest, offset);
                new_routes.insert((offset_src, offset_dest), cost);
            }
        }
        RoutedRoom {
            width: self.width * routed_rooms.width,
            height: self.height * routed_rooms.height,
            routes: new_routes,
        }
    }

}

fn part1(input: &str) -> i64 {
    let rooms = parse(input);
    // println!("{:?}", rooms);
    let mut routed_rooms = RoutedRooms {
        width: rooms.width,
        height: rooms.height,
        rooms: BTreeMap::<char, RoutedRoom>::new(),
    };
    for (&name, room) in rooms.mundane_rooms.iter() {
        println!("routing {name}");
        let mut routed_room = room.route();
        routed_room.optimize_routes();
        routed_rooms.rooms.insert(name, routed_room);
    }
    for round in 0..9 {
        println!("*** ROUND {round} ***");
        let mut new_routed_rooms = BTreeMap::<char, RoutedRoom>::new();
        for (&name, room) in rooms.rec_rooms.iter() {
            println!("expanding {name} ({} x {})", room.width, room.height);
            let mut routed_room = room.expand(&routed_rooms);
            routed_room.optimize_routes();
            println!("doors after optimize: {:?}", routed_room.doors());
            routed_room.show_reach();
            println!("expanded {name} to ({} x {})", routed_room.width, routed_room.height);
            new_routed_rooms.insert(name, routed_room);
        }
        routed_rooms = RoutedRooms {
            width: rooms.width * routed_rooms.width,
            height: rooms.height * routed_rooms.height,
            rooms: new_routed_rooms,
        };
    }
    let initial_room = &routed_rooms.rooms[&'T'];
    let good_paths = initial_room
        .routes
        .iter()
        .filter(|((src, dst), _)| src.1 == 0 && dst.1 == initial_room.width)
        .collect::<Vec<_>>();
    println!("T paths: {good_paths:?}");
    let best_path_cost = good_paths
        .iter()
        .map(|(_, cost)| *cost)
        .min()
        .unwrap();
    best_path_cost - 1
}
