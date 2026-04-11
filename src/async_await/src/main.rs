async fn fetch_data() -> String {
    "success".to_string()
}


fn main() {
    let future = fetch_data();


    let s = fetch_data().await;
    println!("{}", s)


}
