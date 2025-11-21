use segment_objs::{base::Base, utils::Util};

fn main() {
    let util = Util::new(String::from("julia"));
    util.do_something();
    let summ = util.summarize();
    println!("summary: {}", summ);
    util.summon();
}
