use embassy_time::Timer;
use embedded_hal_async::i2c::I2c;

const AHT20_ADDR: u8 = 0x38;

pub async fn initialize<I: I2c>(i2c: &mut I) -> Result<(), I::Error> {
    Timer::after_millis(40).await;
    i2c.write(AHT20_ADDR, &[0xbe, 0x08, 0x00]).await?;

    loop {
        Timer::after_millis(10).await;
        let mut read_buf = [0u8];
        i2c.read(AHT20_ADDR, &mut read_buf).await?;
        let status = read_buf[0];
        if (status & (0b1 << 3)) != 0 {
            break;
        }
    }

    Ok(())
}

pub async fn read_temperature<I: I2c>(i2c: &mut I) -> Result<Option<f32>, I::Error> {
    i2c.write(AHT20_ADDR, &[0xac, 0x33, 0x00]).await?;
    Timer::after_millis(80).await;
    let mut read_buf = [0u8; 7];
    i2c.read(AHT20_ADDR, &mut read_buf[..1]).await?;
    let data_ready = (read_buf[0] & (0b1 << 7)) == 0;
    if data_ready {
        i2c.read(AHT20_ADDR, &mut read_buf).await?;
        let temp_raw_data =
            ((read_buf[3] as u32 & 0xf) << 16) | (read_buf[4] as u32) << 8 | read_buf[5] as u32;
        let celsius = ((temp_raw_data as f32 * 200.) / ((1 << 20) as f32)) - 50.;
        Ok(Some(celsius))
    } else {
        Ok(None)
    }
}
