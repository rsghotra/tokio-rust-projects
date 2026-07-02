use tokio;

#[warn(unused_variables)]
#[allow(dead_code)]

#[derive(Debug)]
struct User {
    name: String,
    age: usize,
}

async fn fetch_user() -> User {
    println!("Fetching user");
    User {
        name: String::from("Hello"),
        age: 23,
    }
}

async fn logging() {
    println!("logging ...");
}

async fn load_config() {
    unimplemented!()
}

async fn load_db() {
    unimplemented!()
}


#[tokio::main]
async fn main() {

    //-> spawn vs await
    //fire and forget types -- usually for logging etc
    tokio::spawn(fetch_user());
    tokio::spawn(logging());

    //within async function, main task will wait for this future to finish
    let user = fetch_user().await;
    println!("{:?}", user);


    //spawn vs join!
    // both futures will be controlled by Main Root task but will be awaiting sequentially
    //sequential;1 sec overhead
    let config = load_config().await;
    let db = load_db().await;


    //interleaving; 1.1 sec overhead
    let (config, db) = tokio::join!(
        load_config(),
        load_db(),
    );

    //select!

    // tokio::select! {
    //     user = fetch_user() = {
    //         //fetch data
    //     },
    //     _ = sleep(Duration::from_secs(5)) => {
    //         //timedout
    //     }
    // }

    // let a = fetch_options_and_calc_greeks("SPY");
    // let b = fetch_options_and_calc_greeks("QQQ");
    // let c = fetch_options_and_calc_greeks("IWM");

    //let (_a, _b, _c) = tokio::join!(a, b, c);
}

// async fn fetch_options_and_calc_greeks(symbols: &str) -> u64 {
//     //aync OPRA request
//     let quotes = fetch_options_quotes(symbol).await?;

//     //CPU heavy Greeks calculations moving to blocking pool -- so other tasks on this thread can run(ofcourse main task is still resp for a, b, c future)
//     let result = tokio::task::spawn_blocking(move || calc_greeks(quotes)).await?;
//     1
// }


