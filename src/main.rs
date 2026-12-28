mod spider;
mod spider_item;
mod spider_list;

use spider::Spider;
use spider_item::Priority;
use spider_item::SpiderItem;
use spider_list::SpiderList;

fn main() {
    println!("TODO List:");

    let item = SpiderItem::new(Priority::Normal, String::from("Eat shit"));

    let item2 = SpiderItem::new(Priority::Normal, String::from("Suck cock"));
    dbg!(&item);

    let mut list = SpiderList::new();

    list.add(item);
    list.add(item2);

    dbg!(&list);

    let instance = Spider::init();
}
