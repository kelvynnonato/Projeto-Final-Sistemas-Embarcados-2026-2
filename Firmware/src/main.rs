#![no_std]
#![no_main]

use panic_halt as _;

use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, OutputType, Speed};
use embassy_stm32::i2c::I2c;
use embassy_stm32::mode::Blocking;
use embassy_stm32::peripherals::TIM2;
use embassy_stm32::time::{hz, Hertz};
use embassy_stm32::timer::low_level::CountingMode;
use embassy_stm32::timer::simple_pwm::{PwmPin, SimplePwm};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Ticker, Timer};

// ======================= AJUSTES (calibre aqui) =======================
const MPU_ADDR: u8 = 0x68; // AD0 em GND = 0x68, em 3V3 = 0x69

// true : eixo do servo perpendicular à placa (a placa varre como ponteiro
//        de relógio, face sempre voltada para a câmera) -> gira em torno de Z
// false: eixo do servo paralelo à placa -> gira em torno de X
const SHAFT_Z: bool = true;

const ALPHA: f32 = 0.98; // peso do giroscópio no filtro (0.95 a 0.99)
const GYRO_SIGN: f32 = 1.0; // -1.0 se o ângulo "fugir" com o IMU parado
const SERVO_SIGN: f32 = 1.0; // -1.0 se o servo correr para o fim de curso
const ANGLE_OFFSET_DEG: f32 = 0.0; // soma ao ângulo medido (corrige IMU torto)

const KI: f32 = 0.2; // ganho por ciclo de 10 ms (reduza se oscilar)
const DEADBAND_DEG: f32 = 1.0; // erro ignorado (evita tremer)
const ALIGNED_DEG: f32 = 2.0; // erro abaixo disso (por um tempo) acende o verde
const UNALIGNED_DEG: f32 = 4.0; // erro acima disso volta para o vermelho
const ALIGN_HOLD_CYCLES: u32 = 20; // ciclos de 10 ms seguidos alinhado (20 = 200 ms)

const CENTER_US: f32 = 1500.0; // pulso do servo no centro
const US_PER_DEG: f32 = 10.0; // ~10 us por grau no MG90S
const LIMIT_DEG: f32 = 80.0; // curso máximo para cada lado
// ======================================================================

/// Ângulo do graveto em relação à vertical (graus). 0 = na vertical.
static ANGLE: Signal<CriticalSectionRawMutex, f32> = Signal::new();
/// true = alinhado (verde), false = corrigindo (vermelho)
static ALIGNED: Signal<CriticalSectionRawMutex, bool> = Signal::new();

/// Retorna (ângulo pelo acelerômetro em graus, velocidade angular em °/s)
fn read_imu(i2c: &mut I2c<'static, Blocking>) -> Option<(f32, f32)> {
    let mut b = [0u8; 14];
    i2c.blocking_write_read(MPU_ADDR, &[0x3B], &mut b).ok()?;

    let ax = i16::from_be_bytes([b[0], b[1]]) as f32;
    let ay = i16::from_be_bytes([b[2], b[3]]) as f32;
    let az = i16::from_be_bytes([b[4], b[5]]) as f32;
    let gx = i16::from_be_bytes([b[8], b[9]]) as f32 / 65.5; // ±500 °/s
    let gz = i16::from_be_bytes([b[12], b[13]]) as f32 / 65.5;

    let (acc_rad, rate) = if SHAFT_Z {
        (libm::atan2f(ax, ay), gz)
    } else {
        (libm::atan2f(-az, ay), gx)
    };

    Some((acc_rad * 57.29578 + ANGLE_OFFSET_DEG, rate))
}

#[embassy_executor::task]
async fn imu_task(mut i2c: I2c<'static, Blocking>) {
    // Configuração do MPU
    let _ = i2c.blocking_write(MPU_ADDR, &[0x6B, 0x01]); // acorda, clock automático
    Timer::after_millis(100).await;
    let _ = i2c.blocking_write(MPU_ADDR, &[0x1A, 0x03]); // passa-baixa ~41 Hz
    let _ = i2c.blocking_write(MPU_ADDR, &[0x1B, 0x08]); // giroscópio ±500 °/s
    let _ = i2c.blocking_write(MPU_ADDR, &[0x1C, 0x00]); // acelerômetro ±2 g
    Timer::after_millis(50).await;

    // Calibra o offset do giroscópio (mantenha o conjunto PARADO por ~1 s)
    let mut bias = 0.0f32;
    let mut n = 0u32;
    for _ in 0..200 {
        if let Some((_, rate)) = read_imu(&mut i2c) {
            bias += rate;
            n += 1;
        }
        Timer::after_millis(5).await;
    }
    if n > 0 {
        bias /= n as f32;
    }

    // Ângulo inicial pelo acelerômetro
    let mut angle = read_imu(&mut i2c).map(|(a, _)| a).unwrap_or(0.0);

    let dt = 0.01f32;
    let mut ticker = Ticker::every(Duration::from_millis(10));

    loop {
        if let Some((acc, rate)) = read_imu(&mut i2c) {
            let w = (rate - bias) * GYRO_SIGN;
            // Filtro complementar: giroscópio (rápido) + acelerômetro (sem deriva)
            angle = ALPHA * (angle + w * dt) + (1.0 - ALPHA) * acc;
            ANGLE.signal(angle);
        }
        ticker.next().await;
    }
}

#[embassy_executor::task]
async fn servo_task(mut pwm: SimplePwm<'static, TIM2>) {
    let mut ch = pwm.ch2();
    ch.enable();
    let max = ch.max_duty_cycle() as f32;

    let mut phi = 0.0f32; // posição do servo em graus (0 = centro)
    ch.set_duty_cycle((max * CENTER_US / 20_000.0) as u16);

    // Começa "não alinhado" (LED vermelho)
    let mut aligned = false;
    let mut ok_cycles = 0u32;
    ALIGNED.signal(false);

    loop {
        let theta = ANGLE.wait().await; // erro: 0° = graveto na vertical
        let err = libm::fabsf(theta);

        if err > DEADBAND_DEG {
            phi -= SERVO_SIGN * KI * theta;
            phi = phi.clamp(-LIMIT_DEG, LIMIT_DEG);
        }

        let us = CENTER_US + phi * US_PER_DEG;
        ch.set_duty_cycle((max * us / 20_000.0) as u16);

        // Decide o estado do LED (com histerese e tempo de confirmação)
        let was_aligned = aligned;
        if aligned {
            if err > UNALIGNED_DEG {
                aligned = false;
                ok_cycles = 0;
            }
        } else if err < ALIGNED_DEG {
            ok_cycles += 1;
            if ok_cycles >= ALIGN_HOLD_CYCLES {
                aligned = true;
            }
        } else {
            ok_cycles = 0;
        }

        // Só avisa a led_task quando o estado muda
        if aligned != was_aligned {
            ALIGNED.signal(aligned);
        }
    }
}

#[embassy_executor::task]
async fn led_task(mut red: Output<'static>, mut green: Output<'static>) {
    loop {
        if ALIGNED.wait().await {
            red.set_low();
            green.set_high();
        } else {
            green.set_low();
            red.set_high();
        }
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());

    // D2 = PA10 (vermelho), D4 = PB5 (verde)
    let red = Output::new(p.PA10, Level::Low, Speed::Low);
    let green = Output::new(p.PB5, Level::Low, Speed::Low);

    // IMU: I2C1, SCL = PB8 (D15), SDA = PB9 (D14), 400 kHz
    let i2c = I2c::new_blocking(p.I2C1, p.PB8, p.PB9, Hertz(400_000), Default::default());

    // Servo: D3 = PB3 (TIM2_CH2), PWM de 50 Hz
    let pwm = SimplePwm::new(
        p.TIM2,
        None,
        Some(PwmPin::new_ch2(p.PB3, OutputType::PushPull)),
        None,
        None,
        hz(50),
        CountingMode::EdgeAlignedUp,
    );

    spawner.spawn(imu_task(i2c)).unwrap();
    spawner.spawn(servo_task(pwm)).unwrap();
    spawner.spawn(led_task(red, green)).unwrap();
}