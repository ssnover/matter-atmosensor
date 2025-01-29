#![no_std]
#![no_main]

use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::{gpio, i2c, timer::timg::TimerGroup};

mod aht20;

const AHT20_ADDR: u8 = 0x38;

#[embassy_executor::task]
async fn run() {
    loop {
        Timer::after(Duration::from_millis(1000)).await;
    }
}

#[esp_hal_embassy::main]
async fn main(spawner: embassy_executor::Spawner) {
    esp_println::logger::init_logger_from_env();
    let peripherals = esp_hal::init(esp_hal::Config::default());

    esp_println::println!("Init!");

    let timer_group_0 = TimerGroup::new(peripherals.TIMG0);
    esp_hal_embassy::init(timer_group_0.timer0);

    let mut led = gpio::Output::new(peripherals.GPIO0, gpio::Level::Low);
    let mut i2c_bus = i2c::master::I2c::new(peripherals.I2C0, i2c::master::Config::default())
        .unwrap()
        .with_scl(peripherals.GPIO2)
        .with_sda(peripherals.GPIO3)
        .into_async();

    spawner.spawn(run()).ok();
    let mut led_state = false;
    led.set_level(led_state.into());

    aht20::initialize(&mut i2c_bus)
        .await
        .inspect_err(|err| {
            esp_println::println!("Error: Failed to initialize AHT20: {err}");
        })
        .unwrap();
    esp_println::println!("Initialized AHT20");

    loop {
        Timer::after(Duration::from_millis(5000)).await;
        led_state = !led_state;
        led.set_level(led_state.into());

        if let Ok(Some(temperature)) = aht20::read_temperature(&mut i2c_bus).await {
            esp_println::println!("Temperature: {temperature:.01} degC");
        }
    }
}
