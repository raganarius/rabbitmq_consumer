use lapin::{Connection, ConnectionProperties};
use futures_util::StreamExt;

mod aggregated_data;

#[tokio::main]
async fn main() {
    let connection = Connection::connect(
        "amqp://transmission:password123@192.168.20.56:5672/%2f",
        ConnectionProperties::default(),
    )
    .await
    .unwrap();

    let channel = connection.create_channel().await.unwrap();

    let mut consumer = channel
        .basic_consume(
            "test_queue".into(),
            "ubuntu_consumer".into(),
            lapin::options::BasicConsumeOptions::default(),
            lapin::types::FieldTable::default(),
    )
    .await
    .unwrap();

    println!("Ubuntu consumer is listening...");

    while let Some(delivery) = consumer.next().await {
    let delivery = delivery.unwrap();

    let data: crate::aggregated_data::AggregatedData =
    serde_json::from_slice(&delivery.data).unwrap();

    println!(
        "Ubuntu received: rpm={}, fuel_flow={}, shaft_power={}, engine_load={}, exhaust_temp={}",
        data.rpm,
        data.fuel_flow,
        data.shaft_power,
        data.engine_load,
        data.exhaust_temp
    );

    delivery
        .ack(lapin::options::BasicAckOptions::default())
        .await
        .unwrap();
}
}