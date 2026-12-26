//! The module `planned_shopping` beside `employment` and `recipe` (ticket 82): the economist's
//! worked example.

use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::number;
use common::planned_shopping::world;
use common::population::id;

#[test]
fn a_household_buys_its_monthly_plan_from_the_firm_that_pays_it_and_nothing_else_moves() {
    let mut model = Model::start(world(true), &catalogue()).unwrap();
    let mut kinds = vec![];
    for _ in 0..21 {
        model.step().unwrap();
        kinds.extend(model.take_events().into_iter().map(|e| e.info.kind));
    }
    let world = model.world();
    // 5 + 63 made - 21 sold.
    assert_eq!(world.stock(id(0), "bread"), Ok(47));
    // 300 - 21 x 10 + 30 wage.
    assert_eq!(number(world, id(1), "money"), 120);
    // 100 + 210 sales - 30 wage, so +180.
    assert_eq!(number(world, id(0), "money"), 280);
    assert_eq!(
        number(world, id(0), "money") + number(world, id(1), "money"),
        400
    );
    assert_eq!(number(world, id(0), "price"), 10);
    assert!(
        !kinds.iter().any(|kind| kind == "hire" || kind == "reprice"),
        "{kinds:?}"
    );
}
