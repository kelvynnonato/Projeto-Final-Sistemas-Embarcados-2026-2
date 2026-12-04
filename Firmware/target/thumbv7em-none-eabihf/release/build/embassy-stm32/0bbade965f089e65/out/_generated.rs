embassy_hal_internal::peripherals_definition!(
    PA0,
    PA1,
    PA2,
    PA3,
    PA4,
    PA5,
    PA6,
    PA7,
    PA8,
    PA9,
    PA10,
    PA11,
    PA12,
    PA13,
    PA14,
    PA15,
    PB0,
    PB1,
    PB2,
    PB3,
    PB4,
    PB5,
    PB6,
    PB7,
    PB8,
    PB9,
    PB10,
    PB11,
    PB12,
    PB13,
    PB14,
    PB15,
    PC0,
    PC1,
    PC2,
    PC3,
    PC4,
    PC5,
    PC6,
    PC7,
    PC8,
    PC9,
    PC10,
    PC11,
    PC12,
    PC13,
    PC14,
    PC15,
    PD2,
    PF0,
    PF1,
    PG10,
    ADC1,
    ADC12_COMMON,
    ADC2,
    ADC3,
    ADC345_COMMON,
    ADC4,
    ADC5,
    COMP1,
    COMP2,
    COMP3,
    COMP4,
    COMP5,
    COMP6,
    COMP7,
    CORDIC,
    CRC,
    CRS,
    DAC1,
    DAC2,
    DAC3,
    DAC4,
    DBGMCU,
    DMA1,
    DMA2,
    DMAMUX1,
    FDCAN1,
    FDCAN2,
    FDCAN3,
    FDCANRAM1,
    FDCANRAM2,
    FDCANRAM3,
    FLASH,
    FMAC,
    HRTIM1,
    I2C1,
    I2C2,
    I2C3,
    I2C4,
    IWDG,
    LPTIM1,
    LPUART1,
    OPAMP1,
    OPAMP2,
    OPAMP3,
    OPAMP4,
    OPAMP5,
    OPAMP6,
    PWR,
    QUADSPI1,
    MCO,
    RCC,
    RNG,
    RTC,
    SAI1,
    SPI1,
    SPI2,
    SPI3,
    SYSCFG,
    TAMP,
    TIM1,
    TIM15,
    TIM16,
    TIM17,
    TIM2,
    TIM20,
    TIM3,
    TIM4,
    TIM5,
    TIM6,
    TIM7,
    TIM8,
    UART4,
    UART5,
    UCPD1,
    UID,
    USART1,
    USART2,
    USART3,
    USB,
    USBRAM,
    VREFBUF,
    VREFINTCAL,
    WWDG,
    EXTI0,
    EXTI1,
    EXTI2,
    EXTI3,
    EXTI4,
    EXTI5,
    EXTI6,
    EXTI7,
    EXTI8,
    EXTI9,
    EXTI10,
    EXTI11,
    EXTI12,
    EXTI13,
    EXTI14,
    EXTI15,
    DMA1_CH1,
    DMA1_CH2,
    DMA1_CH3,
    DMA1_CH4,
    DMA1_CH5,
    DMA1_CH6,
    DMA1_CH7,
    DMA1_CH8,
    DMA2_CH1,
    DMA2_CH2,
    DMA2_CH3,
    DMA2_CH4,
    DMA2_CH5,
    DMA2_CH6,
    DMA2_CH7,
    DMA2_CH8
);
embassy_hal_internal::peripherals_struct!(
    PA0,
    PA1,
    PA2,
    PA3,
    PA4,
    PA5,
    PA6,
    PA7,
    PA8,
    PA9,
    PA10,
    PA11,
    PA12,
    PA13,
    PA14,
    PA15,
    PB0,
    PB1,
    PB2,
    PB3,
    PB4,
    PB5,
    PB6,
    PB7,
    PB8,
    PB9,
    PB10,
    PB11,
    PB12,
    PB13,
    PB14,
    PB15,
    PC0,
    PC1,
    PC2,
    PC3,
    PC4,
    PC5,
    PC6,
    PC7,
    PC8,
    PC9,
    PC10,
    PC11,
    PC12,
    PC13,
    PC14,
    PC15,
    PD2,
    PF0,
    PF1,
    PG10,
    ADC1,
    ADC12_COMMON,
    ADC2,
    ADC3,
    ADC345_COMMON,
    ADC4,
    ADC5,
    COMP1,
    COMP2,
    COMP3,
    COMP4,
    COMP5,
    COMP6,
    COMP7,
    CORDIC,
    CRC,
    CRS,
    DAC1,
    DAC2,
    DAC3,
    DAC4,
    DBGMCU,
    DMA1,
    DMA2,
    DMAMUX1,
    FDCAN1,
    FDCAN2,
    FDCAN3,
    FDCANRAM1,
    FDCANRAM2,
    FDCANRAM3,
    FLASH,
    FMAC,
    HRTIM1,
    I2C1,
    I2C2,
    I2C3,
    I2C4,
    IWDG,
    LPTIM1,
    LPUART1,
    OPAMP1,
    OPAMP2,
    OPAMP3,
    OPAMP4,
    OPAMP5,
    OPAMP6,
    PWR,
    QUADSPI1,
    MCO,
    RCC,
    RNG,
    RTC,
    SAI1,
    SPI1,
    SPI2,
    SPI3,
    SYSCFG,
    TAMP,
    TIM1,
    TIM16,
    TIM17,
    TIM2,
    TIM20,
    TIM3,
    TIM4,
    TIM5,
    TIM6,
    TIM7,
    TIM8,
    UART4,
    UART5,
    UCPD1,
    UID,
    USART1,
    USART2,
    USART3,
    USB,
    USBRAM,
    VREFBUF,
    VREFINTCAL,
    WWDG,
    EXTI0,
    EXTI1,
    EXTI2,
    EXTI3,
    EXTI4,
    EXTI5,
    EXTI6,
    EXTI7,
    EXTI8,
    EXTI9,
    EXTI10,
    EXTI11,
    EXTI12,
    EXTI13,
    EXTI14,
    EXTI15,
    DMA1_CH1,
    DMA1_CH2,
    DMA1_CH3,
    DMA1_CH4,
    DMA1_CH5,
    DMA1_CH6,
    DMA1_CH7,
    DMA1_CH8,
    DMA2_CH1,
    DMA2_CH2,
    DMA2_CH3,
    DMA2_CH4,
    DMA2_CH5,
    DMA2_CH6,
    DMA2_CH7,
    DMA2_CH8
);
embassy_hal_internal::interrupt_mod!(
    WWDG,
    PVD_PVM,
    RTC_TAMP_LSECSS,
    RTC_WKUP,
    FLASH,
    RCC,
    EXTI0,
    EXTI1,
    EXTI2,
    EXTI3,
    EXTI4,
    DMA1_CHANNEL1,
    DMA1_CHANNEL2,
    DMA1_CHANNEL3,
    DMA1_CHANNEL4,
    DMA1_CHANNEL5,
    DMA1_CHANNEL6,
    DMA1_CHANNEL7,
    ADC1_2,
    USB_HP,
    USB_LP,
    FDCAN1_IT0,
    FDCAN1_IT1,
    EXTI9_5,
    TIM1_BRK_TIM15,
    TIM1_UP_TIM16,
    TIM1_TRG_COM_TIM17,
    TIM1_CC,
    TIM2,
    TIM3,
    TIM4,
    I2C1_EV,
    I2C1_ER,
    I2C2_EV,
    I2C2_ER,
    SPI1,
    SPI2,
    USART1,
    USART2,
    USART3,
    EXTI15_10,
    RTC_ALARM,
    USBWAKEUP,
    TIM8_BRK,
    TIM8_UP,
    TIM8_TRG_COM,
    TIM8_CC,
    ADC3,
    FMC,
    LPTIM1,
    TIM5,
    SPI3,
    UART4,
    UART5,
    TIM6_DAC,
    TIM7_DAC,
    DMA2_CHANNEL1,
    DMA2_CHANNEL2,
    DMA2_CHANNEL3,
    DMA2_CHANNEL4,
    DMA2_CHANNEL5,
    ADC4,
    ADC5,
    UCPD1,
    COMP1_2_3,
    COMP4_5_6,
    COMP7,
    HRTIM1_MASTER,
    HRTIM1_TIMA,
    HRTIM1_TIMB,
    HRTIM1_TIMC,
    HRTIM1_TIMD,
    HRTIM1_TIME,
    HRTIM1_FLT,
    HRTIM1_TIMF,
    CRS,
    SAI1,
    TIM20_BRK,
    TIM20_UP,
    TIM20_TRG_COM,
    TIM20_CC,
    FPU,
    I2C4_EV,
    I2C4_ER,
    SPI4,
    FDCAN2_IT0,
    FDCAN2_IT1,
    FDCAN3_IT0,
    FDCAN3_IT1,
    RNG,
    LPUART1,
    I2C3_EV,
    I2C3_ER,
    DMAMUX_OVR,
    QUADSPI,
    DMA1_CHANNEL8,
    DMA2_CHANNEL6,
    DMA2_CHANNEL7,
    DMA2_CHANNEL8,
    CORDIC,
    FMAC,
);
#[cfg(feature = "rt")]
#[interrupt]
fn TIM1_BRK_TIM15() {
    crate::time_driver::get_driver().on_interrupt();
}
pub const MAX_ERASE_SIZE: usize = 4096u32 as usize;
pub mod flash_regions {
    impl crate::flash::FlashBank {
        #[doc = r" Absolute base address."]
        pub fn base(&self) -> u32 {
            match self {
                crate::flash::FlashBank::Bank1 => 134217728u32,
                crate::flash::FlashBank::Bank2 => panic!("Bank 2 not present"),
                crate::flash::FlashBank::Otp => panic!("OTP not present"),
            }
        }
    }
    pub const BANK1_REGION: crate::flash::FlashRegion = crate::flash::FlashRegion {
        bank: crate::flash::FlashBank::Bank1,
        offset: 0u32,
        size: 524288u32,
        erase_size: 4096u32,
        write_size: 8u32,
        erase_value: 255u8,
        _ensure_internal: (),
    };
    #[cfg(flash)]
    pub struct Bank1Region<'d, MODE = crate::flash::Async>(
        pub &'static crate::flash::FlashRegion,
        pub(crate) embassy_hal_internal::Peri<'d, crate::peripherals::FLASH>,
        pub(crate) core::marker::PhantomData<MODE>,
    );
    #[cfg(flash)]
    pub struct FlashLayout<'d, MODE = crate::flash::Async> {
        pub bank1_region: Bank1Region<'d, MODE>,
        _mode: core::marker::PhantomData<MODE>,
    }
    #[cfg(flash)]
    impl<'d, MODE> FlashLayout<'d, MODE> {
        pub(crate) fn new(p: embassy_hal_internal::Peri<'d, crate::peripherals::FLASH>) -> Self {
            Self {
                bank1_region: Bank1Region(
                    &BANK1_REGION,
                    unsafe { p.clone_unchecked() },
                    core::marker::PhantomData,
                ),
                _mode: core::marker::PhantomData,
            }
        }
    }
    pub const FLASH_REGIONS: [&crate::flash::FlashRegion; 1usize] = [&BANK1_REGION];
}
impl crate::rcc::SealedRccPeripheral for peripherals::ADC1 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().adc12sel() {
            crate::pac::rcc::vals::Adcsel::PLL1_P => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_p . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC1" , "pll1_p")
            },
            crate::pac::rcc::vals::Adcsel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC1" , "sys")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "ADC1"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC1" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((11u8, 13u8)),
            (19u8, 13u8),
            Some(0u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::ADC1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::ADC2 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().adc12sel() {
            crate::pac::rcc::vals::Adcsel::PLL1_P => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_p . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC2" , "pll1_p")
            },
            crate::pac::rcc::vals::Adcsel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC2" , "sys")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "ADC2"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC2" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((11u8, 13u8)),
            (19u8, 13u8),
            Some(0u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::ADC2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::ADC3 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().adc345sel() {
            crate::pac::rcc::vals::Adcsel::PLL1_P => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_p . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC3" , "pll1_p")
            },
            crate::pac::rcc::vals::Adcsel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC3" , "sys")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "ADC3"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC3" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((11u8, 14u8)),
            (19u8, 14u8),
            Some(1u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::ADC3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::ADC4 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().adc345sel() {
            crate::pac::rcc::vals::Adcsel::PLL1_P => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_p . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC4" , "pll1_p")
            },
            crate::pac::rcc::vals::Adcsel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC4" , "sys")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "ADC4"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC4" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((11u8, 14u8)),
            (19u8, 14u8),
            Some(1u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::ADC4 {}
impl crate::rcc::SealedRccPeripheral for peripherals::ADC5 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().adc345sel() {
            crate::pac::rcc::vals::Adcsel::PLL1_P => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_p . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC5" , "pll1_p")
            },
            crate::pac::rcc::vals::Adcsel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC5" , "sys")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "ADC5"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "ADC5" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((11u8, 14u8)),
            (19u8, 14u8),
            Some(1u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::ADC5 {}
impl crate::rcc::SealedRccPeripheral for peripherals::COMP1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP1" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (24u8, 0u8),
            Some(2u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::COMP1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::COMP2 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP2" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP2" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (24u8, 0u8),
            Some(2u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::COMP2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::COMP3 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP3" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP3" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (24u8, 0u8),
            Some(2u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::COMP3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::COMP4 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP4" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP4" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (24u8, 0u8),
            Some(2u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::COMP4 {}
impl crate::rcc::SealedRccPeripheral for peripherals::COMP5 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP5" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP5" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (24u8, 0u8),
            Some(2u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::COMP5 {}
impl crate::rcc::SealedRccPeripheral for peripherals::COMP6 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP6" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP6" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (24u8, 0u8),
            Some(2u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::COMP6 {}
impl crate::rcc::SealedRccPeripheral for peripherals::COMP7 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP7" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "COMP7" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (24u8, 0u8),
            Some(2u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::COMP7 {}
impl crate::rcc::SealedRccPeripheral for peripherals::CORDIC {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CORDIC" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CORDIC" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((10u8, 3u8)),
            (18u8, 3u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::CORDIC {}
impl crate::rcc::SealedRccPeripheral for peripherals::CRC {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CRC" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CRC" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((10u8, 12u8)),
            (18u8, 12u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::CRC {}
impl crate::rcc::SealedRccPeripheral for peripherals::CRS {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CRS" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CRS" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 8u8)),
            (22u8, 8u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::CRS {}
impl crate::rcc::SealedRccPeripheral for peripherals::DAC1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DAC1" , "hclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DAC1" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((11u8, 16u8)),
            (19u8, 16u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DAC1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::DAC2 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DAC2" , "hclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DAC2" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((11u8, 17u8)),
            (19u8, 17u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DAC2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::DAC3 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DAC3" , "hclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DAC3" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((11u8, 18u8)),
            (19u8, 18u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DAC3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::DAC4 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DAC4" , "hclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DAC4" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((11u8, 19u8)),
            (19u8, 19u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DAC4 {}
impl crate::rcc::SealedRccPeripheral for peripherals::DMA1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMA1" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMA1" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((10u8, 0u8)),
            (18u8, 0u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DMA1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::DMA2 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMA2" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMA2" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((10u8, 1u8)),
            (18u8, 1u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DMA2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::DMAMUX1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMAMUX1" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMAMUX1" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((10u8, 2u8)),
            (18u8, 2u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DMAMUX1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::FDCAN1 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().fdcansel() {
            crate::pac::rcc::vals::Fdcansel::HSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN1" , "hse")
            },
            crate::pac::rcc::vals::Fdcansel::PLL1_Q => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_q . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN1" , "pll1_q")
            },
            crate::pac::rcc::vals::Fdcansel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN1" , "pclk1")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "FDCAN1"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN1" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 25u8)),
            (22u8, 25u8),
            Some(3u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::FDCAN1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::FDCAN2 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().fdcansel() {
            crate::pac::rcc::vals::Fdcansel::HSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN2" , "hse")
            },
            crate::pac::rcc::vals::Fdcansel::PLL1_Q => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_q . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN2" , "pll1_q")
            },
            crate::pac::rcc::vals::Fdcansel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN2" , "pclk1")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "FDCAN2"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 25u8)),
            (22u8, 25u8),
            Some(3u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::FDCAN2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::FDCAN3 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().fdcansel() {
            crate::pac::rcc::vals::Fdcansel::HSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN3" , "hse")
            },
            crate::pac::rcc::vals::Fdcansel::PLL1_Q => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_q . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN3" , "pll1_q")
            },
            crate::pac::rcc::vals::Fdcansel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN3" , "pclk1")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "FDCAN3"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FDCAN3" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 25u8)),
            (22u8, 25u8),
            Some(3u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::FDCAN3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::FLASH {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FLASH" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FLASH" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((10u8, 8u8)),
            (18u8, 8u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::FLASH {}
impl crate::rcc::SealedRccPeripheral for peripherals::FMAC {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FMAC" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "FMAC" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((10u8, 4u8)),
            (18u8, 4u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::FMAC {}
impl crate::rcc::SealedRccPeripheral for peripherals::HRTIM1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "HRTIM1" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "HRTIM1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 26u8)),
            (24u8, 26u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::HRTIM1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C1 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().i2c1sel() {
            crate::pac::rcc::vals::I2csel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "pclk1")
            },
            crate::pac::rcc::vals::I2csel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "sys")
            },
            crate::pac::rcc::vals::I2csel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "hsi")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "I2C1"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 21u8)),
            (22u8, 21u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C2 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().i2c2sel() {
            crate::pac::rcc::vals::I2csel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "pclk1")
            },
            crate::pac::rcc::vals::I2csel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "sys")
            },
            crate::pac::rcc::vals::I2csel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "hsi")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "I2C2"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 22u8)),
            (22u8, 22u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C3 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().i2c3sel() {
            crate::pac::rcc::vals::I2csel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "pclk1")
            },
            crate::pac::rcc::vals::I2csel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "sys")
            },
            crate::pac::rcc::vals::I2csel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "hsi")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "I2C3"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 30u8)),
            (22u8, 30u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C4 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr2().read().i2c4sel() {
            crate::pac::rcc::vals::I2csel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "pclk1")
            },
            crate::pac::rcc::vals::I2csel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "sys")
            },
            crate::pac::rcc::vals::I2csel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "hsi")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "I2C4"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((15u8, 1u8)),
            (23u8, 1u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C4 {}
impl crate::rcc::SealedRccPeripheral for peripherals::LPTIM1 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().lptim1sel() {
            crate::pac::rcc::vals::Lptimsel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "LPTIM1" , "pclk1")
            },
            crate::pac::rcc::vals::Lptimsel::LSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "LPTIM1" , "lsi")
            },
            crate::pac::rcc::vals::Lptimsel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "LPTIM1" , "hsi")
            },
            crate::pac::rcc::vals::Lptimsel::LSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "LPTIM1" , "lse")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "LPTIM1"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "LPTIM1" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 31u8)),
            (22u8, 31u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop2,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::LPTIM1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::LPUART1 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().lpuart1sel() {
            crate::pac::rcc::vals::Uartsel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "LPUART1" , "pclk1")
            },
            crate::pac::rcc::vals::Uartsel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "LPUART1" , "sys")
            },
            crate::pac::rcc::vals::Uartsel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "LPUART1" , "hsi")
            },
            crate::pac::rcc::vals::Uartsel::LSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "LPUART1" , "lse")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "LPUART1"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "LPUART1" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((15u8, 0u8)),
            (23u8, 0u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop2,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::LPUART1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::PWR {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PWR" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PWR" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 28u8)),
            (22u8, 28u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::PWR {}
impl crate::rcc::SealedRccPeripheral for peripherals::QUADSPI1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk3 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "QUADSPI1" , "hclk3")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk3 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "QUADSPI1" , "hclk3")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((12u8, 8u8)),
            (20u8, 8u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::QUADSPI1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::RNG {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "RNG" , "hclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "RNG" , "hclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((11u8, 26u8)),
            (19u8, 26u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::RNG {}
impl crate::rcc::SealedRccPeripheral for peripherals::RTC {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.bdcr().read().rtcsel() {
            crate::pac::rcc::vals::Rtcsel::LSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "RTC" , "lse")
            },
            crate::pac::rcc::vals::Rtcsel::LSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "RTC" , "lsi")
            },
            crate::pac::rcc::vals::Rtcsel::HSE_DIV_32 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "RTC" , "hse") / 32u32
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "RTC"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "RTC" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (22u8, 10u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Standby,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::RTC {}
impl crate::rcc::SealedRccPeripheral for peripherals::SAI1 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().sai1sel() {
            crate::pac::rcc::vals::Saisel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SAI1" , "sys")
            },
            crate::pac::rcc::vals::Saisel::PLL1_Q => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_q . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SAI1" , "pll1_q")
            },
            crate::pac::rcc::vals::Saisel::I2S_CKIN => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . i2s_ckin . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SAI1" , "i2s_ckin")
            },
            crate::pac::rcc::vals::Saisel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SAI1" , "hsi")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "SAI1"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SAI1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 21u8)),
            (24u8, 21u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SAI1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 12u8)),
            (24u8, 12u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI2 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 14u8)),
            (22u8, 14u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI3 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 15u8)),
            (22u8, 15u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SYSCFG {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SYSCFG" , "pclk2")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SYSCFG" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 0u8)),
            (24u8, 0u8),
            Some(2u8),
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SYSCFG {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM1" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 11u8)),
            (24u8, 11u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM15 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM15" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM15" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 16u8)),
            (24u8, 16u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM15 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM16 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM16" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM16" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 17u8)),
            (24u8, 17u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM16 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM17 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM17" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM17" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 18u8)),
            (24u8, 18u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM17 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM2 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM2" , "pclk1_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 0u8)),
            (22u8, 0u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM20 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM20" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM20" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 20u8)),
            (24u8, 20u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM20 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM3 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM3" , "pclk1_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM3" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 1u8)),
            (22u8, 1u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM4 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM4" , "pclk1_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM4" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 2u8)),
            (22u8, 2u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM4 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM5 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM5" , "pclk1_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM5" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 3u8)),
            (22u8, 3u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM5 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM6 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM6" , "pclk1_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM6" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 4u8)),
            (22u8, 4u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM6 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM7 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM7" , "pclk1_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM7" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 5u8)),
            (22u8, 5u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM7 {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM8 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM8" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM8" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 13u8)),
            (24u8, 13u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM8 {}
impl crate::rcc::SealedRccPeripheral for peripherals::UART4 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().uart4sel() {
            crate::pac::rcc::vals::Uartsel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UART4" , "pclk1")
            },
            crate::pac::rcc::vals::Uartsel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UART4" , "sys")
            },
            crate::pac::rcc::vals::Uartsel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UART4" , "hsi")
            },
            crate::pac::rcc::vals::Uartsel::LSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UART4" , "lse")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "UART4"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UART4" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 19u8)),
            (22u8, 19u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::UART4 {}
impl crate::rcc::SealedRccPeripheral for peripherals::UART5 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().uart5sel() {
            crate::pac::rcc::vals::Uartsel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UART5" , "pclk1")
            },
            crate::pac::rcc::vals::Uartsel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UART5" , "sys")
            },
            crate::pac::rcc::vals::Uartsel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UART5" , "hsi")
            },
            crate::pac::rcc::vals::Uartsel::LSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UART5" , "lse")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "UART5"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UART5" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 20u8)),
            (22u8, 20u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::UART5 {}
impl crate::rcc::SealedRccPeripheral for peripherals::UCPD1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UCPD1" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UCPD1" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((15u8, 8u8)),
            (23u8, 8u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::UCPD1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::USART1 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().usart1sel() {
            crate::pac::rcc::vals::Usart1sel::PCLK2 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART1" , "pclk2")
            },
            crate::pac::rcc::vals::Usart1sel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART1" , "sys")
            },
            crate::pac::rcc::vals::Usart1sel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART1" , "hsi")
            },
            crate::pac::rcc::vals::Usart1sel::LSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART1" , "lse")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "USART1"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((16u8, 14u8)),
            (24u8, 14u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::USART1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::USART2 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().usart2sel() {
            crate::pac::rcc::vals::Uartsel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART2" , "pclk1")
            },
            crate::pac::rcc::vals::Uartsel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART2" , "sys")
            },
            crate::pac::rcc::vals::Uartsel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART2" , "hsi")
            },
            crate::pac::rcc::vals::Uartsel::LSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART2" , "lse")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "USART2"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 17u8)),
            (22u8, 17u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::USART2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::USART3 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().usart3sel() {
            crate::pac::rcc::vals::Uartsel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART3" , "pclk1")
            },
            crate::pac::rcc::vals::Uartsel::SYS => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . sys . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART3" , "sys")
            },
            crate::pac::rcc::vals::Uartsel::HSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART3" , "hsi")
            },
            crate::pac::rcc::vals::Uartsel::LSE => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . lse . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART3" , "lse")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "USART3"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USART3" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 18u8)),
            (22u8, 18u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::USART3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::USB {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr().read().clk48sel() {
            crate::pac::rcc::vals::Clk48sel::HSI48 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi48 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USB" , "hsi48")
            },
            crate::pac::rcc::vals::Clk48sel::PLL1_Q => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pll1_q . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USB" , "pll1_q")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "USB"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "USB" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((14u8, 23u8)),
            (22u8, 23u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::USB {}
impl crate::rcc::SealedRccPeripheral for peripherals::WWDG {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "WWDG" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "WWDG" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            None,
            (22u8, 11u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::WWDG {}
pub(crate) static mut REFCOUNTS: [u8; 4usize] = [0u8, 0u8, 0u8, 0u8];
pub mod mux {
    pub use crate::pac::rcc::vals::Adcsel;
    pub use crate::pac::rcc::vals::Clk48sel;
    pub use crate::pac::rcc::vals::Fdcansel;
    pub use crate::pac::rcc::vals::I2csel;
    pub use crate::pac::rcc::vals::Lptimsel;
    pub use crate::pac::rcc::vals::Rtcsel;
    pub use crate::pac::rcc::vals::Saisel;
    pub use crate::pac::rcc::vals::Uartsel;
    pub use crate::pac::rcc::vals::Usart1sel;
    #[derive(Clone, Copy)]
    #[non_exhaustive]
    pub struct ClockMux {
        pub rtcsel: Rtcsel,
        pub adc12sel: Adcsel,
        pub adc345sel: Adcsel,
        pub clk48sel: Clk48sel,
        pub fdcansel: Fdcansel,
        pub i2c1sel: I2csel,
        pub i2c2sel: I2csel,
        pub i2c3sel: I2csel,
        pub lptim1sel: Lptimsel,
        pub lpuart1sel: Uartsel,
        pub sai1sel: Saisel,
        pub uart4sel: Uartsel,
        pub uart5sel: Uartsel,
        pub usart1sel: Usart1sel,
        pub usart2sel: Uartsel,
        pub usart3sel: Uartsel,
        pub i2c4sel: I2csel,
    }
    impl ClockMux {
        pub(crate) const fn default() -> Self {
            unsafe { ::core::mem::zeroed() }
        }
    }
    impl Default for ClockMux {
        fn default() -> Self {
            Self::default()
        }
    }
    impl ClockMux {
        pub(crate) fn init(&self) {
            crate::pac::RCC.bdcr().modify(|w| {
                w.set_rtcsel(self.rtcsel);
            });
            crate::pac::RCC.ccipr().modify(|w| {
                w.set_adc12sel(self.adc12sel);
                w.set_adc345sel(self.adc345sel);
                w.set_clk48sel(self.clk48sel);
                w.set_fdcansel(self.fdcansel);
                w.set_i2c1sel(self.i2c1sel);
                w.set_i2c2sel(self.i2c2sel);
                w.set_i2c3sel(self.i2c3sel);
                w.set_lptim1sel(self.lptim1sel);
                w.set_lpuart1sel(self.lpuart1sel);
                w.set_sai1sel(self.sai1sel);
                w.set_uart4sel(self.uart4sel);
                w.set_uart5sel(self.uart5sel);
                w.set_usart1sel(self.usart1sel);
                w.set_usart2sel(self.usart2sel);
                w.set_usart3sel(self.usart3sel);
            });
            crate::pac::RCC.ccipr2().modify(|w| {
                w.set_i2c4sel(self.i2c4sel);
            });
        }
    }
}
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(C)]
pub struct Clocks {
    pub hclk1: crate::time::MaybeHertz,
    pub hclk2: crate::time::MaybeHertz,
    pub hclk3: crate::time::MaybeHertz,
    pub hse: crate::time::MaybeHertz,
    pub hsi: crate::time::MaybeHertz,
    pub hsi48: crate::time::MaybeHertz,
    pub i2s_ckin: crate::time::MaybeHertz,
    pub lse: crate::time::MaybeHertz,
    pub lsi: crate::time::MaybeHertz,
    pub pclk1: crate::time::MaybeHertz,
    pub pclk1_tim: crate::time::MaybeHertz,
    pub pclk2: crate::time::MaybeHertz,
    pub pclk2_tim: crate::time::MaybeHertz,
    pub pll1_p: crate::time::MaybeHertz,
    pub pll1_q: crate::time::MaybeHertz,
    pub rtc: crate::time::MaybeHertz,
    pub sys: crate::time::MaybeHertz,
}
pub unsafe fn init_mdma() {}
pub unsafe fn init_dma() {}
pub unsafe fn init_bdma() {
    crate::pac::RCC.ahb1enr().modify(|w| w.set_dma1en(true));
    crate::pac::RCC.ahb1enr().modify(|w| w.set_dma2en(true));
}
pub unsafe fn init_dmamux() {
    crate::pac::RCC.ahb1enr().modify(|w| w.set_dmamux1en(true));
}
pub unsafe fn init_gpdma() {}
pub unsafe fn init_gpio() {
    crate::pac::RCC.ahb2enr().modify(|w| w.set_gpioaen(true));
    crate::pac::RCC.ahb2enr().modify(|w| w.set_gpioben(true));
    crate::pac::RCC.ahb2enr().modify(|w| w.set_gpiocen(true));
    crate::pac::RCC.ahb2enr().modify(|w| w.set_gpioden(true));
    crate::pac::RCC.ahb2enr().modify(|w| w.set_gpioeen(true));
    crate::pac::RCC.ahb2enr().modify(|w| w.set_gpiofen(true));
    crate::pac::RCC.ahb2enr().modify(|w| w.set_gpiogen(true));
}
impl_adc_pin!(ADC1, PA0, 1u8);
impl_adc_pin!(ADC1, PA1, 2u8);
impl_adc_pin!(ADC1, PA2, 3u8);
impl_adc_pin!(ADC1, PA3, 4u8);
impl_adc_pin!(ADC1, PB0, 15u8);
impl_adc_pin!(ADC1, PB1, 12u8);
impl_adc_pin!(ADC1, PB11, 14u8);
impl_adc_pin!(ADC1, PB12, 11u8);
impl_adc_pin!(ADC1, PB14, 5u8);
impl_adc_pin!(ADC1, PC0, 6u8);
impl_adc_pin!(ADC1, PC1, 7u8);
impl_adc_pin!(ADC1, PC2, 8u8);
impl_adc_pin!(ADC1, PC3, 9u8);
impl_adc_pin!(ADC1, PF0, 10u8);
impl_adc_pair!(ADC1, PA0, PA1, 1u8);
impl_adc_pair!(ADC1, PA1, PA2, 2u8);
impl_adc_pair!(ADC1, PA2, PA3, 3u8);
impl_adc_pair!(ADC1, PA3, PB14, 4u8);
impl_adc_pair!(ADC1, PB14, PC0, 5u8);
impl_adc_pair!(ADC1, PC0, PC1, 6u8);
impl_adc_pair!(ADC1, PC1, PC2, 7u8);
impl_adc_pair!(ADC1, PC2, PC3, 8u8);
impl_adc_pair!(ADC1, PC3, PF0, 9u8);
impl_adc_pair!(ADC1, PF0, PB12, 10u8);
impl_adc_pair!(ADC1, PB12, PB1, 11u8);
impl_adc_pair!(ADC1, PB0, PB11, 15u8);
impl_adc_pin!(ADC2, PA0, 1u8);
impl_adc_pin!(ADC2, PA1, 2u8);
impl_adc_pin!(ADC2, PA4, 17u8);
impl_adc_pin!(ADC2, PA5, 13u8);
impl_adc_pin!(ADC2, PA6, 3u8);
impl_adc_pin!(ADC2, PA7, 4u8);
impl_adc_pin!(ADC2, PB11, 14u8);
impl_adc_pin!(ADC2, PB15, 15u8);
impl_adc_pin!(ADC2, PB2, 12u8);
impl_adc_pin!(ADC2, PC0, 6u8);
impl_adc_pin!(ADC2, PC1, 7u8);
impl_adc_pin!(ADC2, PC2, 8u8);
impl_adc_pin!(ADC2, PC3, 9u8);
impl_adc_pin!(ADC2, PC4, 5u8);
impl_adc_pin!(ADC2, PC5, 11u8);
impl_adc_pin!(ADC2, PF1, 10u8);
impl_adc_pair!(ADC2, PA0, PA1, 1u8);
impl_adc_pair!(ADC2, PA1, PA6, 2u8);
impl_adc_pair!(ADC2, PA6, PA7, 3u8);
impl_adc_pair!(ADC2, PA7, PC4, 4u8);
impl_adc_pair!(ADC2, PC4, PC0, 5u8);
impl_adc_pair!(ADC2, PC0, PC1, 6u8);
impl_adc_pair!(ADC2, PC1, PC2, 7u8);
impl_adc_pair!(ADC2, PC2, PC3, 8u8);
impl_adc_pair!(ADC2, PC3, PF1, 9u8);
impl_adc_pair!(ADC2, PF1, PC5, 10u8);
impl_adc_pair!(ADC2, PC5, PB2, 11u8);
impl_adc_pair!(ADC2, PB11, PA5, 14u8);
impl_adc_pair!(ADC2, PB15, PB11, 15u8);
impl_adc_pin!(ADC3, PB0, 12u8);
impl_adc_pin!(ADC3, PB1, 1u8);
impl_adc_pin!(ADC3, PB13, 5u8);
impl_adc_pin!(ADC4, PB12, 3u8);
impl_adc_pin!(ADC4, PB14, 4u8);
impl_adc_pin!(ADC4, PB15, 5u8);
impl_adc_pair!(ADC4, PB12, PB14, 3u8);
impl_adc_pair!(ADC4, PB14, PB15, 4u8);
impl_adc_pin!(ADC5, PA8, 1u8);
impl_adc_pin!(ADC5, PA9, 2u8);
impl_adc_pair!(ADC5, PA8, PA9, 1u8);
impl_comp_inm_pin!(COMP1, PA0, 1u8);
impl_comp_inp_pin!(COMP1, PA1, 0u8);
impl_comp_inm_pin!(COMP1, PA4, 0u8);
impl_comp_inp_pin!(COMP1, PB1, 1u8);
impl_comp_inm_pin!(COMP2, PA2, 1u8);
impl_comp_inp_pin!(COMP2, PA3, 1u8);
impl_comp_inm_pin!(COMP2, PA5, 0u8);
impl_comp_inp_pin!(COMP2, PA7, 0u8);
impl_comp_inp_pin!(COMP3, PA0, 0u8);
impl_comp_inm_pin!(COMP3, PC0, 1u8);
impl_comp_inp_pin!(COMP3, PC1, 1u8);
impl_comp_inm_pin!(COMP3, PF1, 0u8);
impl_comp_inp_pin!(COMP4, PB0, 0u8);
impl_comp_inm_pin!(COMP4, PB2, 1u8);
impl_comp_inm_pin!(COMP5, PB10, 0u8);
impl_comp_inp_pin!(COMP5, PB13, 0u8);
impl_comp_inp_pin!(COMP6, PB11, 0u8);
impl_comp_inm_pin!(COMP6, PB15, 1u8);
impl_comp_inm_pin!(COMP7, PB12, 1u8);
impl_comp_inp_pin!(COMP7, PB14, 0u8);
pin_trait_impl!(crate::dac::DacPin<Ch1>, DAC1, PA4, 0u8);
pin_trait_impl!(crate::dac::DacPin<Ch2>, DAC1, PA5, 0u8);
pin_trait_impl!(crate::dac::DacPin<Ch1>, DAC2, PA6, 0u8);
pin_trait_impl!(crate::can::RxPin, FDCAN1, PA11, 9u8);
pin_trait_impl!(crate::can::TxPin, FDCAN1, PA12, 9u8);
pin_trait_impl!(crate::can::RxPin, FDCAN1, PB8, 9u8);
pin_trait_impl!(crate::can::TxPin, FDCAN1, PB9, 9u8);
pin_trait_impl!(crate::can::RxPin, FDCAN2, PB12, 9u8);
pin_trait_impl!(crate::can::TxPin, FDCAN2, PB13, 9u8);
pin_trait_impl!(crate::can::RxPin, FDCAN2, PB5, 9u8);
pin_trait_impl!(crate::can::TxPin, FDCAN2, PB6, 9u8);
pin_trait_impl!(crate::can::TxPin, FDCAN3, PA15, 11u8);
pin_trait_impl!(crate::can::RxPin, FDCAN3, PA8, 11u8);
pin_trait_impl!(crate::can::RxPin, FDCAN3, PB3, 11u8);
pin_trait_impl!(crate::can::TxPin, FDCAN3, PB4, 11u8);
pin_trait_impl!(crate::hrtim::ChannelBPin, HRTIM1, PA10, 13u8);
pin_trait_impl!(crate::hrtim::ChannelBComplementaryPin, HRTIM1, PA11, 13u8);
pin_trait_impl!(crate::hrtim::ChannelAPin, HRTIM1, PA8, 13u8);
pin_trait_impl!(crate::hrtim::ChannelAComplementaryPin, HRTIM1, PA9, 13u8);
pin_trait_impl!(crate::hrtim::ChannelCPin, HRTIM1, PB12, 13u8);
pin_trait_impl!(crate::hrtim::ChannelCComplementaryPin, HRTIM1, PB13, 13u8);
pin_trait_impl!(crate::hrtim::ChannelDPin, HRTIM1, PB14, 13u8);
pin_trait_impl!(crate::hrtim::ChannelDComplementaryPin, HRTIM1, PB15, 13u8);
pin_trait_impl!(crate::hrtim::ChannelFPin, HRTIM1, PC6, 13u8);
pin_trait_impl!(crate::hrtim::ChannelFComplementaryPin, HRTIM1, PC7, 13u8);
pin_trait_impl!(crate::hrtim::ChannelEPin, HRTIM1, PC8, 3u8);
pin_trait_impl!(crate::hrtim::ChannelEComplementaryPin, HRTIM1, PC9, 3u8);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C1,
    PA13,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C1,
    PA14,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C1,
    PA15,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C1,
    PB7,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C1,
    PB8,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C1,
    PB9,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C2,
    PA8,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C2,
    PA9,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C2,
    PC4,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C2,
    PF0,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C3,
    PA8,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C3,
    PB5,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C3,
    PC11,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C3,
    PC8,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C3,
    PC9,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C4,
    PA13,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C4,
    PB7,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C4,
    PC6,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C4,
    PC7,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(crate::lptim::OutputPin, LPTIM1, PA14, 1u8);
pin_trait_impl!(crate::lptim::OutputPin, LPTIM1, PB2, 1u8);
pin_trait_impl!(crate::lptim::OutputPin, LPTIM1, PC1, 1u8);
pin_trait_impl!(
    crate::usart::TxPin,
    LPUART1,
    PA2,
    12u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    LPUART1,
    PA3,
    12u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CtsPin,
    LPUART1,
    PA6,
    12u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::DePin,
    LPUART1,
    PB1,
    12u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RtsPin,
    LPUART1,
    PB1,
    12u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    LPUART1,
    PB10,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    LPUART1,
    PB11,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::DePin,
    LPUART1,
    PB12,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RtsPin,
    LPUART1,
    PB12,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CtsPin,
    LPUART1,
    PB13,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    LPUART1,
    PC0,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    LPUART1,
    PC1,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
impl_opamp_vp_pin!(OPAMP1, PA1, 0u8);
impl_opamp_vout_pin!(OPAMP1, PA2);
impl_opamp_external_output!(OPAMP1, ADC1, 3u8);
impl_opamp_bias_pin!(OPAMP1, PA3, 0u8);
impl_opamp_vn_pin!(OPAMP1, PA3, 0u8);
impl_opamp_vp_pin!(OPAMP1, PA3, 1u8);
impl_opamp_vp_pin!(OPAMP1, PA7, 2u8);
impl_opamp_vn_pin!(OPAMP1, PC5, 1u8);
impl_opamp_bias_pin!(OPAMP2, PA5, 0u8);
impl_opamp_vn_pin!(OPAMP2, PA5, 0u8);
impl_opamp_vout_pin!(OPAMP2, PA6);
impl_opamp_external_output!(OPAMP2, ADC2, 3u8);
impl_opamp_vp_pin!(OPAMP2, PA7, 0u8);
impl_opamp_vp_pin!(OPAMP2, PB0, 2u8);
impl_opamp_vp_pin!(OPAMP2, PB14, 1u8);
impl_opamp_vn_pin!(OPAMP2, PC5, 1u8);
impl_opamp_vp_pin!(OPAMP3, PA1, 2u8);
impl_opamp_vp_pin!(OPAMP3, PB0, 0u8);
impl_opamp_vout_pin!(OPAMP3, PB1);
impl_opamp_external_output!(OPAMP3, ADC1, 12u8);
impl_opamp_external_output!(OPAMP3, ADC3, 1u8);
impl_opamp_vn_pin!(OPAMP3, PB10, 1u8);
impl_opamp_vp_pin!(OPAMP3, PB13, 1u8);
impl_opamp_bias_pin!(OPAMP3, PB2, 0u8);
impl_opamp_vn_pin!(OPAMP3, PB2, 0u8);
impl_opamp_bias_pin!(OPAMP4, PB10, 0u8);
impl_opamp_vn_pin!(OPAMP4, PB10, 0u8);
impl_opamp_vp_pin!(OPAMP4, PB11, 2u8);
impl_opamp_vout_pin!(OPAMP4, PB12);
impl_opamp_external_output!(OPAMP4, ADC1, 11u8);
impl_opamp_external_output!(OPAMP4, ADC4, 3u8);
impl_opamp_vp_pin!(OPAMP4, PB13, 0u8);
impl_opamp_vn_pin!(OPAMP5, PA3, 1u8);
impl_opamp_vout_pin!(OPAMP5, PA8);
impl_opamp_external_output!(OPAMP5, ADC5, 1u8);
impl_opamp_vp_pin!(OPAMP5, PB14, 0u8);
impl_opamp_bias_pin!(OPAMP5, PB15, 0u8);
impl_opamp_vn_pin!(OPAMP5, PB15, 0u8);
impl_opamp_vp_pin!(OPAMP5, PC3, 2u8);
impl_opamp_bias_pin!(OPAMP6, PA1, 0u8);
impl_opamp_vn_pin!(OPAMP6, PA1, 0u8);
impl_opamp_vn_pin!(OPAMP6, PB1, 1u8);
impl_opamp_vout_pin!(OPAMP6, PB11);
impl_opamp_external_output!(OPAMP6, ADC1, 14u8);
impl_opamp_external_output!(OPAMP6, ADC2, 14u8);
impl_opamp_vp_pin!(OPAMP6, PB12, 0u8);
impl_opamp_vp_pin!(OPAMP6, PB13, 2u8);
pin_trait_impl!(crate::qspi::BK1NSSPin, QUADSPI1, PA2, 10u8);
pin_trait_impl!(crate::qspi::SckPin, QUADSPI1, PA3, 10u8);
pin_trait_impl!(crate::qspi::BK1D3Pin, QUADSPI1, PA6, 10u8);
pin_trait_impl!(crate::qspi::BK1D2Pin, QUADSPI1, PA7, 10u8);
pin_trait_impl!(crate::qspi::BK1D1Pin, QUADSPI1, PB0, 10u8);
pin_trait_impl!(crate::qspi::BK1D0Pin, QUADSPI1, PB1, 10u8);
pin_trait_impl!(crate::qspi::SckPin, QUADSPI1, PB10, 10u8);
pin_trait_impl!(crate::qspi::BK1NSSPin, QUADSPI1, PB11, 10u8);
pin_trait_impl!(crate::qspi::BK2D1Pin, QUADSPI1, PB2, 10u8);
pin_trait_impl!(crate::qspi::BK2D0Pin, QUADSPI1, PC1, 10u8);
pin_trait_impl!(crate::qspi::BK2D1Pin, QUADSPI1, PC2, 10u8);
pin_trait_impl!(crate::qspi::BK2D2Pin, QUADSPI1, PC3, 10u8);
pin_trait_impl!(crate::qspi::BK2D3Pin, QUADSPI1, PC4, 10u8);
pin_trait_impl!(crate::rcc::McoPin, MCO, PA8, 0u8);
pin_trait_impl!(crate::rcc::McoPin, MCO, PG10, 0u8);
pin_trait_impl!(crate::sai::SdPin<A>, SAI1, PA10, 14u8);
pin_trait_impl!(crate::sai::SdPin<B>, SAI1, PA13, 13u8);
pin_trait_impl!(crate::sai::FsPin<B>, SAI1, PA14, 13u8);
pin_trait_impl!(crate::sai::MclkPin<A>, SAI1, PA3, 13u8);
pin_trait_impl!(crate::sai::FsPin<B>, SAI1, PA4, 13u8);
pin_trait_impl!(crate::sai::SckPin<A>, SAI1, PA8, 14u8);
pin_trait_impl!(crate::sai::FsPin<A>, SAI1, PA9, 14u8);
pin_trait_impl!(crate::sai::SckPin<A>, SAI1, PB10, 14u8);
pin_trait_impl!(crate::sai::SckPin<B>, SAI1, PB3, 14u8);
pin_trait_impl!(crate::sai::MclkPin<B>, SAI1, PB4, 14u8);
pin_trait_impl!(crate::sai::SdPin<B>, SAI1, PB5, 12u8);
pin_trait_impl!(crate::sai::FsPin<B>, SAI1, PB6, 14u8);
pin_trait_impl!(crate::sai::MclkPin<A>, SAI1, PB8, 14u8);
pin_trait_impl!(crate::sai::FsPin<A>, SAI1, PB9, 14u8);
pin_trait_impl!(crate::sai::SdPin<A>, SAI1, PC1, 13u8);
pin_trait_impl!(crate::sai::SdPin<A>, SAI1, PC3, 13u8);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI1,
    PA15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI1,
    PA4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI1,
    PA5,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI1,
    PA6,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI1,
    PA7,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI1,
    PB3,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI1,
    PB4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI1,
    PB5,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI2,
    PA10,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::I2sSdPin,
    SPI2,
    PA11,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI2,
    PA11,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MckPin,
    SPI2,
    PA8,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI2,
    PB12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI2,
    PB12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI2,
    PB13,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI2,
    PB13,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI2,
    PB14,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::I2sSdPin,
    SPI2,
    PB15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI2,
    PB15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MckPin,
    SPI2,
    PC6,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI2,
    PF0,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI2,
    PF0,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI2,
    PF1,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI2,
    PF1,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI3,
    PA15,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI3,
    PA15,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI3,
    PA4,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI3,
    PA4,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MckPin,
    SPI3,
    PA9,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI3,
    PB3,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI3,
    PB3,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI3,
    PB4,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::I2sSdPin,
    SPI3,
    PB5,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI3,
    PB5,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI3,
    PC10,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI3,
    PC10,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI3,
    PC11,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::I2sSdPin,
    SPI3,
    PC12,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI3,
    PC12,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MckPin,
    SPI3,
    PC7,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM1,
    PA10,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn2>,
    TIM1,
    PA11,
    12u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM1,
    PA11,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM1,
    PA11,
    11u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch2>,
    TIM1,
    PA12,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM1,
    PA12,
    11u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM1,
    PA14,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM1,
    PA15,
    9u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM1,
    PA6,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM1,
    PA7,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM1,
    PA8,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM1,
    PA9,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch2>,
    TIM1,
    PB0,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch3>,
    TIM1,
    PB1,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM1,
    PB10,
    12u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM1,
    PB12,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM1,
    PB13,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch2>,
    TIM1,
    PB14,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch3>,
    TIM1,
    PB15,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM1,
    PB8,
    12u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch3>,
    TIM1,
    PB9,
    12u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM1,
    PC0,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM1,
    PC1,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM1,
    PC13,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM1,
    PC13,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM1,
    PC2,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn2>,
    TIM1,
    PC3,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM1,
    PC3,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM1,
    PC4,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch4>,
    TIM1,
    PC5,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch3>,
    TIM1,
    PF0,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM15,
    PA1,
    9u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM15,
    PA2,
    9u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM15,
    PA3,
    9u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM15,
    PA9,
    9u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM15,
    PB14,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM15,
    PB15,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM15,
    PB15,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM15,
    PC5,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM16,
    PA12,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM16,
    PA13,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM16,
    PA6,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM16,
    PB4,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM16,
    PB5,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM16,
    PB6,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM16,
    PB8,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM17,
    PA10,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM17,
    PA7,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM17,
    PB4,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM17,
    PB5,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM17,
    PB7,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM17,
    PB9,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM2,
    PA0,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM2,
    PA0,
    14u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM2,
    PA1,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM2,
    PA10,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM2,
    PA15,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM2,
    PA15,
    14u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM2,
    PA2,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM2,
    PA3,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM2,
    PA5,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM2,
    PA5,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM2,
    PA9,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM2,
    PB10,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM2,
    PB11,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM2,
    PB3,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM20,
    PB2,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM20,
    PC2,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM20,
    PC8,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM3,
    PA4,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM3,
    PA6,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM3,
    PA7,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM3,
    PB0,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM3,
    PB1,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM3,
    PB3,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM3,
    PB4,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM3,
    PB5,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM3,
    PB7,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM3,
    PC6,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM3,
    PC7,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM3,
    PC8,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM3,
    PC9,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM3,
    PD2,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM4,
    PA11,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM4,
    PA12,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM4,
    PA13,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM4,
    PA8,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM4,
    PB3,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM4,
    PB6,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM4,
    PB7,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM4,
    PB8,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM4,
    PB9,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM5,
    PA0,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM5,
    PA1,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM5,
    PA2,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM5,
    PA3,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM5,
    PB12,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM5,
    PB2,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM5,
    PC12,
    1u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM8,
    PA0,
    9u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM8,
    PA0,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM8,
    PA10,
    11u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM8,
    PA14,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM8,
    PA15,
    2u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM8,
    PA6,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM8,
    PA7,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch2>,
    TIM8,
    PB0,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch3>,
    TIM8,
    PB1,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM8,
    PB3,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch2>,
    TIM8,
    PB4,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch3>,
    TIM8,
    PB5,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn2>,
    TIM8,
    PB6,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM8,
    PB6,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::ExternalTriggerPin,
    TIM8,
    PB6,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM8,
    PB7,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM8,
    PB8,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM8,
    PB9,
    10u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch1>,
    TIM8,
    PC10,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch2>,
    TIM8,
    PC11,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch3>,
    TIM8,
    PC12,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerComplementaryPin<Ch4>,
    TIM8,
    PC13,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM8,
    PC6,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM8,
    PC7,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch3>,
    TIM8,
    PC8,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn2>,
    TIM8,
    PC9,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch4>,
    TIM8,
    PC9,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::BreakInputPin<BkIn1>,
    TIM8,
    PD2,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::DePin,
    UART4,
    PA15,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RtsPin,
    UART4,
    PA15,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CtsPin,
    UART4,
    PB7,
    14u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    UART4,
    PC10,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    UART4,
    PC11,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::DePin,
    UART5,
    PB4,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RtsPin,
    UART5,
    PB4,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CtsPin,
    UART5,
    PB5,
    14u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    UART5,
    PC12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    UART5,
    PD2,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(crate::ucpd::Cc2Pin, UCPD1, PB4, 0u8);
pin_trait_impl!(crate::ucpd::Cc1Pin, UCPD1, PB6, 0u8);
pin_trait_impl!(
    crate::usart::RxPin,
    USART1,
    PA10,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CtsPin,
    USART1,
    PA11,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::DePin,
    USART1,
    PA12,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RtsPin,
    USART1,
    PA12,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CkPin,
    USART1,
    PA8,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART1,
    PA9,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART1,
    PB6,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART1,
    PB7,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART1,
    PC4,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART1,
    PC5,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CtsPin,
    USART2,
    PA0,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::DePin,
    USART2,
    PA1,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RtsPin,
    USART2,
    PA1,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART2,
    PA14,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART2,
    PA15,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART2,
    PA2,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART2,
    PA3,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CkPin,
    USART2,
    PA4,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART2,
    PB3,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART2,
    PB4,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CkPin,
    USART2,
    PB5,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CtsPin,
    USART3,
    PA13,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART3,
    PB10,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART3,
    PB11,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CkPin,
    USART3,
    PB12,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CtsPin,
    USART3,
    PB13,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::DePin,
    USART3,
    PB14,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RtsPin,
    USART3,
    PB14,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART3,
    PB8,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART3,
    PB9,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::TxPin,
    USART3,
    PC10,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::RxPin,
    USART3,
    PC11,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::usart::CkPin,
    USART3,
    PC12,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(crate::usb::DmPin, USB, PA11, 0u8);
pin_trait_impl!(crate::usb::DpPin, USB, PA12, 0u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM1_CC1, 0u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM1_CC2, 1u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM1_CC3, 2u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM2_CC2, 3u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM3_TRGO, 4u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM4_CC4, 5u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, EXTI11_TRG, 6u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM8_TRGO, 7u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM8_TRGO2, 8u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM1_TRGO, 9u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM1_TRGO2, 10u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM2_TRGO, 11u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM4_TRGO, 12u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM6_TRGO, 13u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM15_TRGO, 14u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM3_CC4, 15u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM20_TRGO, 16u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM20_TRGO2, 17u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM20_CC1, 18u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM20_CC2, 19u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM20_CC3, 20u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, HRTIM_ADC_TRG1, 21u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, HRTIM_ADC_TRG3, 22u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, HRTIM_ADC_TRG5, 23u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, HRTIM_ADC_TRG6, 24u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, HRTIM_ADC_TRG7, 25u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, HRTIM_ADC_TRG8, 26u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, HRTIM_ADC_TRG9, 27u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, HRTIM_ADC_TRG10, 28u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, LPTIMOUT, 29u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC1, TIM7_TRGO, 30u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM1_TRGO, 0u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM1_CC4, 1u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM2_TRGO, 2u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM2_CC1, 3u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM3_CC4, 4u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, EXTI15_TRG, 6u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM8_CC4, 7u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM1_TRGO2, 8u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM8_TRGO, 9u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM8_TRGO2, 10u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM3_CC3, 11u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM3_TRGO, 12u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM3_CC1, 13u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM6_TRGO, 14u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM15_TRGO, 15u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM20_TRGO, 16u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM20_TRGO2, 17u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM20_CC4, 18u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, HRTIM_ADC_TRG2, 19u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, HRTIM_ADC_TRG4, 20u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, HRTIM_ADC_TRG5, 21u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, HRTIM_ADC_TRG6, 22u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, HRTIM_ADC_TRG7, 23u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, HRTIM_ADC_TRG8, 24u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, HRTIM_ADC_TRG9, 25u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, HRTIM_ADC_TRG10, 26u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM16_CC1, 27u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, LPTIMOUT, 29u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC1, TIM7_TRGO, 30u8);
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA1_CH1, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA1_CH2, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA1_CH3, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA1_CH4, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA1_CH5, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA1_CH6, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA1_CH7, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA1_CH8, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA2_CH1, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA2_CH2, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA2_CH3, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA2_CH4, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA2_CH5, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA2_CH6, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA2_CH7, 5u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC1, DMA2_CH8, 5u8, {});
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM1_CC1, 0u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM1_CC2, 1u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM1_CC3, 2u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM2_CC2, 3u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM3_TRGO, 4u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM4_CC4, 5u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, EXTI11_TRG, 6u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM8_TRGO, 7u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM8_TRGO2, 8u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM1_TRGO, 9u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM1_TRGO2, 10u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM2_TRGO, 11u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM4_TRGO, 12u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM6_TRGO, 13u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM15_TRGO, 14u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM3_CC4, 15u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM20_TRGO, 16u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM20_TRGO2, 17u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM20_CC1, 18u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM20_CC2, 19u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM20_CC3, 20u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, HRTIM_ADC_TRG1, 21u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, HRTIM_ADC_TRG3, 22u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, HRTIM_ADC_TRG5, 23u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, HRTIM_ADC_TRG6, 24u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, HRTIM_ADC_TRG7, 25u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, HRTIM_ADC_TRG8, 26u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, HRTIM_ADC_TRG9, 27u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, HRTIM_ADC_TRG10, 28u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, LPTIMOUT, 29u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC2, TIM7_TRGO, 30u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM1_TRGO, 0u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM1_CC4, 1u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM2_TRGO, 2u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM2_CC1, 3u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM3_CC4, 4u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, EXTI15_TRG, 6u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM8_CC4, 7u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM1_TRGO2, 8u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM8_TRGO, 9u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM8_TRGO2, 10u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM3_CC3, 11u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM3_TRGO, 12u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM3_CC1, 13u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM6_TRGO, 14u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM15_TRGO, 15u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM20_TRGO, 16u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM20_TRGO2, 17u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM20_CC4, 18u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, HRTIM_ADC_TRG2, 19u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, HRTIM_ADC_TRG4, 20u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, HRTIM_ADC_TRG5, 21u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, HRTIM_ADC_TRG6, 22u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, HRTIM_ADC_TRG7, 23u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, HRTIM_ADC_TRG8, 24u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, HRTIM_ADC_TRG9, 25u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, HRTIM_ADC_TRG10, 26u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM16_CC1, 27u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, LPTIMOUT, 29u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC2, TIM7_TRGO, 30u8);
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA1_CH1, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA1_CH2, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA1_CH3, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA1_CH4, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA1_CH5, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA1_CH6, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA1_CH7, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA1_CH8, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA2_CH1, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA2_CH2, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA2_CH3, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA2_CH4, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA2_CH5, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA2_CH6, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA2_CH7, 36u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC2, DMA2_CH8, 36u8, {});
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM3_CC1, 0u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM2_CC3, 1u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM1_CC3, 2u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM8_CC1, 3u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM3_TRGO, 4u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, EXTI2_TRG, 5u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM4_CC1, 6u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM8_TRGO, 7u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM8_TRGO2, 8u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM1_TRGO, 9u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM1_TRGO2, 10u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM2_TRGO, 11u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM4_TRGO, 12u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM6_TRGO, 13u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM15_TRGO, 14u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM2_CC1, 15u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM20_TRGO, 16u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM20_TRGO2, 17u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM20_CC1, 18u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, HRTIM_ADC_TRG2, 19u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, HRTIM_ADC_TRG4, 20u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, HRTIM_ADC_TRG1, 21u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, HRTIM_ADC_TRG3, 22u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, HRTIM_ADC_TRG5, 23u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, HRTIM_ADC_TRG6, 24u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, HRTIM_ADC_TRG7, 25u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, HRTIM_ADC_TRG8, 26u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, HRTIM_ADC_TRG9, 27u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, HRTIM_ADC_TRG10, 28u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, LPTIMOUT, 29u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC3, TIM7_TRGO, 30u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM1_TRGO, 0u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM1_CC4, 1u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM2_TRGO, 2u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM8_CC2, 3u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM4_CC3, 4u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM4_CC4, 6u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM8_CC4, 7u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM1_TRGO2, 8u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM8_TRGO, 9u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM8_TRGO2, 10u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM1_CC3, 11u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM3_TRGO, 12u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, EXTI3_TRG, 13u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM6_TRGO, 14u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM15_TRGO, 15u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM20_TRGO, 16u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM20_TRGO2, 17u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM20_CC2, 18u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, HRTIM_ADC_TRG2, 19u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, HRTIM_ADC_TRG4, 20u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, HRTIM_ADC_TRG5, 21u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, HRTIM_ADC_TRG6, 22u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, HRTIM_ADC_TRG7, 23u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, HRTIM_ADC_TRG8, 24u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, HRTIM_ADC_TRG9, 25u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, HRTIM_ADC_TRG10, 26u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, HRTIM_ADC_TRG1, 27u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, HRTIM_ADC_TRG3, 28u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, LPTIMOUT, 29u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC3, TIM7_TRGO, 30u8);
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA1_CH1, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA1_CH2, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA1_CH3, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA1_CH4, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA1_CH5, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA1_CH6, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA1_CH7, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA1_CH8, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA2_CH1, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA2_CH2, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA2_CH3, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA2_CH4, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA2_CH5, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA2_CH6, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA2_CH7, 37u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC3, DMA2_CH8, 37u8, {});
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM3_CC1, 0u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM2_CC3, 1u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM1_CC3, 2u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM8_CC1, 3u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM3_TRGO, 4u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, EXTI2_TRG, 5u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM4_CC1, 6u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM8_TRGO, 7u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM8_TRGO2, 8u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM1_TRGO, 9u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM1_TRGO2, 10u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM2_TRGO, 11u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM4_TRGO, 12u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM6_TRGO, 13u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM15_TRGO, 14u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM2_CC1, 15u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM20_TRGO, 16u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM20_TRGO2, 17u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM20_CC1, 18u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, HRTIM_ADC_TRG2, 19u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, HRTIM_ADC_TRG4, 20u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, HRTIM_ADC_TRG1, 21u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, HRTIM_ADC_TRG3, 22u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, HRTIM_ADC_TRG5, 23u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, HRTIM_ADC_TRG6, 24u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, HRTIM_ADC_TRG7, 25u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, HRTIM_ADC_TRG8, 26u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, HRTIM_ADC_TRG9, 27u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, HRTIM_ADC_TRG10, 28u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, LPTIMOUT, 29u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC4, TIM7_TRGO, 30u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM1_TRGO, 0u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM1_CC4, 1u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM2_TRGO, 2u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM8_CC2, 3u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM4_CC3, 4u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM4_CC4, 6u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM8_CC4, 7u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM1_TRGO2, 8u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM8_TRGO, 9u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM8_TRGO2, 10u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM1_CC3, 11u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM3_TRGO, 12u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, EXTI3_TRG, 13u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM6_TRGO, 14u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM15_TRGO, 15u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM20_TRGO, 16u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM20_TRGO2, 17u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM20_CC2, 18u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, HRTIM_ADC_TRG2, 19u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, HRTIM_ADC_TRG4, 20u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, HRTIM_ADC_TRG5, 21u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, HRTIM_ADC_TRG6, 22u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, HRTIM_ADC_TRG7, 23u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, HRTIM_ADC_TRG8, 24u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, HRTIM_ADC_TRG9, 25u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, HRTIM_ADC_TRG10, 26u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, HRTIM_ADC_TRG1, 27u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, HRTIM_ADC_TRG3, 28u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, LPTIMOUT, 29u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC4, TIM7_TRGO, 30u8);
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA1_CH1, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA1_CH2, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA1_CH3, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA1_CH4, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA1_CH5, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA1_CH6, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA1_CH7, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA1_CH8, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA2_CH1, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA2_CH2, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA2_CH3, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA2_CH4, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA2_CH5, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA2_CH6, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA2_CH7, 38u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC4, DMA2_CH8, 38u8, {});
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM3_CC1, 0u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM2_CC3, 1u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM1_CC3, 2u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM8_CC1, 3u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM3_TRGO, 4u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, EXTI2_TRG, 5u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM4_CC1, 6u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM8_TRGO, 7u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM8_TRGO2, 8u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM1_TRGO, 9u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM1_TRGO2, 10u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM2_TRGO, 11u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM4_TRGO, 12u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM6_TRGO, 13u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM15_TRGO, 14u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM2_CC1, 15u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM20_TRGO, 16u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM20_TRGO2, 17u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM20_CC1, 18u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, HRTIM_ADC_TRG2, 19u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, HRTIM_ADC_TRG4, 20u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, HRTIM_ADC_TRG1, 21u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, HRTIM_ADC_TRG3, 22u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, HRTIM_ADC_TRG5, 23u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, HRTIM_ADC_TRG6, 24u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, HRTIM_ADC_TRG7, 25u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, HRTIM_ADC_TRG8, 26u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, HRTIM_ADC_TRG9, 27u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, HRTIM_ADC_TRG10, 28u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, LPTIMOUT, 29u8);
trigger_trait_impl!(crate::adc::RegularTrigger, ADC5, TIM7_TRGO, 30u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM1_TRGO, 0u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM1_CC4, 1u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM2_TRGO, 2u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM8_CC2, 3u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM4_CC3, 4u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM4_CC4, 6u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM8_CC4, 7u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM1_TRGO2, 8u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM8_TRGO, 9u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM8_TRGO2, 10u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM1_CC3, 11u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM3_TRGO, 12u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, EXTI3_TRG, 13u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM6_TRGO, 14u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM15_TRGO, 15u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM20_TRGO, 16u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM20_TRGO2, 17u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM20_CC2, 18u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, HRTIM_ADC_TRG2, 19u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, HRTIM_ADC_TRG4, 20u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, HRTIM_ADC_TRG5, 21u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, HRTIM_ADC_TRG6, 22u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, HRTIM_ADC_TRG7, 23u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, HRTIM_ADC_TRG8, 24u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, HRTIM_ADC_TRG9, 25u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, HRTIM_ADC_TRG10, 26u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, HRTIM_ADC_TRG1, 27u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, HRTIM_ADC_TRG3, 28u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, LPTIMOUT, 29u8);
trigger_trait_impl!(crate::adc::InjectedTrigger, ADC5, TIM7_TRGO, 30u8);
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA1_CH1, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA1_CH2, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA1_CH3, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA1_CH4, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA1_CH5, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA1_CH6, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA1_CH7, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA1_CH8, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA2_CH1, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA2_CH2, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA2_CH3, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA2_CH4, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA2_CH5, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA2_CH6, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA2_CH7, 39u8, {});
dma_trait_impl!(crate::adc::RxDma, ADC5, DMA2_CH8, 39u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA1_CH1, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA1_CH2, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA1_CH3, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA1_CH4, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA1_CH5, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA1_CH6, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA1_CH7, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA1_CH8, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA2_CH1, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA2_CH2, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA2_CH3, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA2_CH4, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA2_CH5, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA2_CH6, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA2_CH7, 112u8, {});
dma_trait_impl!(crate::cordic::ReadDma, CORDIC, DMA2_CH8, 112u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA1_CH1, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA1_CH2, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA1_CH3, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA1_CH4, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA1_CH5, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA1_CH6, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA1_CH7, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA1_CH8, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA2_CH1, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA2_CH2, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA2_CH3, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA2_CH4, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA2_CH5, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA2_CH6, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA2_CH7, 113u8, {});
dma_trait_impl!(crate::cordic::WriteDma, CORDIC, DMA2_CH8, 113u8, {});
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, TIM8_TRGO, 1u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, HRTIM_DAC_TRG1, 15u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, TIM7_TRGO, 2u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, TIM15_TRGO, 3u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, TIM2_TRGO, 4u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, EXTI9_TRG, 6u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, TIM6_TRGO, 7u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, TIM3_TRGO, 8u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, HRTIM_DAC_RESET_TRG1, 9u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, HRTIM_DAC_RESET_TRG2, 10u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, HRTIM_DAC_RESET_TRG3, 11u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, HRTIM_DAC_RESET_TRG4, 12u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, HRTIM_DAC_RESET_TRG5, 13u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC1, HRTIM_DAC_RESET_TRG6, 14u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC1, TIM8_TRGO, 1u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC1, TIM7_TRGO, 2u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC1, TIM15_TRGO, 3u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC1, TIM2_TRGO, 4u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC1, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC1, EXTI10_TRG, 6u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC1, TIM6_TRGO, 7u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC1, TIM3_TRGO, 8u8);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC1,
    HRTIM_DAC_STEP_TRG1,
    9u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC1,
    HRTIM_DAC_STEP_TRG2,
    10u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC1,
    HRTIM_DAC_STEP_TRG3,
    11u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC1,
    HRTIM_DAC_STEP_TRG4,
    12u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC1,
    HRTIM_DAC_STEP_TRG5,
    13u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC1,
    HRTIM_DAC_STEP_TRG6,
    14u8
);
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA1_CH1, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA1_CH2, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA1_CH3, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA1_CH4, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA1_CH5, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA1_CH6, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA1_CH7, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA1_CH8, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA2_CH1, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA2_CH2, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA2_CH3, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA2_CH4, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA2_CH5, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA2_CH6, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA2_CH7, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC1, DMA2_CH8, 6u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA1_CH1, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA1_CH2, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA1_CH3, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA1_CH4, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA1_CH5, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA1_CH6, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA1_CH7, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA1_CH8, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA2_CH1, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA2_CH2, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA2_CH3, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA2_CH4, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA2_CH5, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA2_CH6, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA2_CH7, 7u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC1, DMA2_CH8, 7u8, {});
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, TIM8_TRGO, 1u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, HRTIM_DAC_TRG2, 15u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, TIM7_TRGO, 2u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, TIM15_TRGO, 3u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, TIM2_TRGO, 4u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, EXTI9_TRG, 6u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, TIM6_TRGO, 7u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, TIM3_TRGO, 8u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, HRTIM_DAC_RESET_TRG1, 9u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, HRTIM_DAC_RESET_TRG2, 10u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, HRTIM_DAC_RESET_TRG3, 11u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, HRTIM_DAC_RESET_TRG4, 12u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, HRTIM_DAC_RESET_TRG5, 13u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC2, HRTIM_DAC_RESET_TRG6, 14u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC2, TIM8_TRGO, 1u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC2, TIM7_TRGO, 2u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC2, TIM15_TRGO, 3u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC2, TIM2_TRGO, 4u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC2, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC2, EXTI10_TRG, 6u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC2, TIM6_TRGO, 7u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC2, TIM3_TRGO, 8u8);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC2,
    HRTIM_DAC_STEP_TRG1,
    9u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC2,
    HRTIM_DAC_STEP_TRG2,
    10u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC2,
    HRTIM_DAC_STEP_TRG3,
    11u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC2,
    HRTIM_DAC_STEP_TRG4,
    12u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC2,
    HRTIM_DAC_STEP_TRG5,
    13u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC2,
    HRTIM_DAC_STEP_TRG6,
    14u8
);
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA1_CH1, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA1_CH2, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA1_CH3, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA1_CH4, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA1_CH5, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA1_CH6, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA1_CH7, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA1_CH8, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA2_CH1, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA2_CH2, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA2_CH3, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA2_CH4, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA2_CH5, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA2_CH6, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA2_CH7, 41u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC2, DMA2_CH8, 41u8, {});
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, TIM1_TRGO, 1u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, HRTIM_DAC_TRG3, 15u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, TIM7_TRGO, 2u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, TIM15_TRGO, 3u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, TIM2_TRGO, 4u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, EXTI9_TRG, 6u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, TIM6_TRGO, 7u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, TIM3_TRGO, 8u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, HRTIM_DAC_RESET_TRG1, 9u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, HRTIM_DAC_RESET_TRG2, 10u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, HRTIM_DAC_RESET_TRG3, 11u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, HRTIM_DAC_RESET_TRG4, 12u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, HRTIM_DAC_RESET_TRG5, 13u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC3, HRTIM_DAC_RESET_TRG6, 14u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC3, TIM1_TRGO, 1u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC3, TIM7_TRGO, 2u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC3, TIM15_TRGO, 3u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC3, TIM2_TRGO, 4u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC3, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC3, EXTI10_TRG, 6u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC3, TIM6_TRGO, 7u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC3, TIM3_TRGO, 8u8);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC3,
    HRTIM_DAC_STEP_TRG1,
    9u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC3,
    HRTIM_DAC_STEP_TRG2,
    10u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC3,
    HRTIM_DAC_STEP_TRG3,
    11u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC3,
    HRTIM_DAC_STEP_TRG4,
    12u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC3,
    HRTIM_DAC_STEP_TRG5,
    13u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC3,
    HRTIM_DAC_STEP_TRG6,
    14u8
);
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA1_CH1, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA1_CH2, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA1_CH3, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA1_CH4, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA1_CH5, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA1_CH6, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA1_CH7, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA1_CH8, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA2_CH1, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA2_CH2, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA2_CH3, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA2_CH4, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA2_CH5, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA2_CH6, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA2_CH7, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC3, DMA2_CH8, 102u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA1_CH1, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA1_CH2, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA1_CH3, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA1_CH4, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA1_CH5, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA1_CH6, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA1_CH7, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA1_CH8, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA2_CH1, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA2_CH2, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA2_CH3, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA2_CH4, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA2_CH5, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA2_CH6, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA2_CH7, 103u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC3, DMA2_CH8, 103u8, {});
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, TIM8_TRGO, 1u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, HRTIM_DAC_TRG1, 15u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, TIM7_TRGO, 2u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, TIM15_TRGO, 3u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, TIM2_TRGO, 4u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, EXTI9_TRG, 6u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, TIM6_TRGO, 7u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, TIM3_TRGO, 8u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, HRTIM_DAC_RESET_TRG1, 9u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, HRTIM_DAC_RESET_TRG2, 10u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, HRTIM_DAC_RESET_TRG3, 11u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, HRTIM_DAC_RESET_TRG4, 12u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, HRTIM_DAC_RESET_TRG5, 13u8);
trigger_trait_impl!(crate::dac::ChannelTrigger, DAC4, HRTIM_DAC_RESET_TRG6, 14u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC4, TIM8_TRGO, 1u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC4, TIM7_TRGO, 2u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC4, TIM15_TRGO, 3u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC4, TIM2_TRGO, 4u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC4, TIM4_TRGO, 5u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC4, EXTI10_TRG, 6u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC4, TIM6_TRGO, 7u8);
trigger_trait_impl!(crate::dac::ChannelIncTrigger, DAC4, TIM3_TRGO, 8u8);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC4,
    HRTIM_DAC_STEP_TRG1,
    9u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC4,
    HRTIM_DAC_STEP_TRG2,
    10u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC4,
    HRTIM_DAC_STEP_TRG3,
    11u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC4,
    HRTIM_DAC_STEP_TRG4,
    12u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC4,
    HRTIM_DAC_STEP_TRG5,
    13u8
);
trigger_trait_impl!(
    crate::dac::ChannelIncTrigger,
    DAC4,
    HRTIM_DAC_STEP_TRG6,
    14u8
);
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA1_CH1, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA1_CH2, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA1_CH3, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA1_CH4, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA1_CH5, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA1_CH6, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA1_CH7, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA1_CH8, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA2_CH1, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA2_CH2, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA2_CH3, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA2_CH4, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA2_CH5, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA2_CH6, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA2_CH7, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch1>, DAC4, DMA2_CH8, 104u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA1_CH1, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA1_CH2, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA1_CH3, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA1_CH4, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA1_CH5, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA1_CH6, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA1_CH7, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA1_CH8, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA2_CH1, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA2_CH2, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA2_CH3, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA2_CH4, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA2_CH5, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA2_CH6, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA2_CH7, 105u8, {});
dma_trait_impl!(crate::dac::Dma<Ch2>, DAC4, DMA2_CH8, 105u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA1_CH1, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA1_CH2, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA1_CH3, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA1_CH4, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA1_CH5, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA1_CH6, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA1_CH7, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA1_CH8, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA2_CH1, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA2_CH2, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA2_CH3, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA2_CH4, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA2_CH5, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA2_CH6, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA2_CH7, 16u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, DMA2_CH8, 16u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA1_CH1, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA1_CH2, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA1_CH3, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA1_CH4, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA1_CH5, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA1_CH6, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA1_CH7, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA1_CH8, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA2_CH1, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA2_CH2, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA2_CH3, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA2_CH4, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA2_CH5, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA2_CH6, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA2_CH7, 17u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, DMA2_CH8, 17u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA1_CH1, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA1_CH2, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA1_CH3, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA1_CH4, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA1_CH5, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA1_CH6, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA1_CH7, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA1_CH8, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA2_CH1, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA2_CH2, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA2_CH3, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA2_CH4, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA2_CH5, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA2_CH6, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA2_CH7, 18u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, DMA2_CH8, 18u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA1_CH1, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA1_CH2, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA1_CH3, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA1_CH4, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA1_CH5, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA1_CH6, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA1_CH7, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA1_CH8, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA2_CH1, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA2_CH2, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA2_CH3, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA2_CH4, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA2_CH5, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA2_CH6, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA2_CH7, 19u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, DMA2_CH8, 19u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA1_CH1, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA1_CH2, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA1_CH3, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA1_CH4, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA1_CH5, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA1_CH6, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA1_CH7, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA1_CH8, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA2_CH1, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA2_CH2, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA2_CH3, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA2_CH4, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA2_CH5, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA2_CH6, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA2_CH7, 20u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, DMA2_CH8, 20u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA1_CH1, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA1_CH2, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA1_CH3, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA1_CH4, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA1_CH5, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA1_CH6, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA1_CH7, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA1_CH8, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA2_CH1, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA2_CH2, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA2_CH3, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA2_CH4, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA2_CH5, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA2_CH6, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA2_CH7, 21u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, DMA2_CH8, 21u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA1_CH1, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA1_CH2, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA1_CH3, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA1_CH4, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA1_CH5, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA1_CH6, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA1_CH7, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA1_CH8, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA2_CH1, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA2_CH2, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA2_CH3, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA2_CH4, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA2_CH5, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA2_CH6, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA2_CH7, 22u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, DMA2_CH8, 22u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA1_CH1, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA1_CH2, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA1_CH3, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA1_CH4, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA1_CH5, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA1_CH6, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA1_CH7, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA1_CH8, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA2_CH1, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA2_CH2, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA2_CH3, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA2_CH4, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA2_CH5, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA2_CH6, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA2_CH7, 23u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, DMA2_CH8, 23u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA1_CH1, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA1_CH2, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA1_CH3, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA1_CH4, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA1_CH5, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA1_CH6, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA1_CH7, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA1_CH8, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA2_CH1, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA2_CH2, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA2_CH3, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA2_CH4, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA2_CH5, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA2_CH6, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA2_CH7, 34u8, {});
dma_trait_impl!(crate::usart::RxDma, LPUART1, DMA2_CH8, 34u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA1_CH1, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA1_CH2, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA1_CH3, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA1_CH4, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA1_CH5, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA1_CH6, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA1_CH7, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA1_CH8, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA2_CH1, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA2_CH2, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA2_CH3, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA2_CH4, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA2_CH5, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA2_CH6, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA2_CH7, 35u8, {});
dma_trait_impl!(crate::usart::TxDma, LPUART1, DMA2_CH8, 35u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA1_CH1, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA1_CH2, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA1_CH3, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA1_CH4, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA1_CH5, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA1_CH6, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA1_CH7, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA1_CH8, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA2_CH1, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA2_CH2, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA2_CH3, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA2_CH4, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA2_CH5, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA2_CH6, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA2_CH7, 108u8, {});
dma_trait_impl!(crate::sai::Dma<A>, SAI1, DMA2_CH8, 108u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA1_CH1, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA1_CH2, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA1_CH3, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA1_CH4, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA1_CH5, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA1_CH6, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA1_CH7, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA1_CH8, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA2_CH1, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA2_CH2, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA2_CH3, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA2_CH4, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA2_CH5, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA2_CH6, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA2_CH7, 109u8, {});
dma_trait_impl!(crate::sai::Dma<B>, SAI1, DMA2_CH8, 109u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA1_CH1, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA1_CH2, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA1_CH3, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA1_CH4, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA1_CH5, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA1_CH6, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA1_CH7, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA1_CH8, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA2_CH1, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA2_CH2, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA2_CH3, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA2_CH4, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA2_CH5, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA2_CH6, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA2_CH7, 10u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, DMA2_CH8, 10u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA1_CH1, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA1_CH2, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA1_CH3, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA1_CH4, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA1_CH5, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA1_CH6, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA1_CH7, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA1_CH8, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA2_CH1, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA2_CH2, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA2_CH3, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA2_CH4, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA2_CH5, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA2_CH6, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA2_CH7, 11u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, DMA2_CH8, 11u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA1_CH1, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA1_CH2, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA1_CH3, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA1_CH4, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA1_CH5, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA1_CH6, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA1_CH7, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA1_CH8, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA2_CH1, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA2_CH2, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA2_CH3, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA2_CH4, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA2_CH5, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA2_CH6, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA2_CH7, 12u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, DMA2_CH8, 12u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA1_CH1, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA1_CH2, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA1_CH3, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA1_CH4, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA1_CH5, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA1_CH6, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA1_CH7, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA1_CH8, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA2_CH1, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA2_CH2, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA2_CH3, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA2_CH4, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA2_CH5, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA2_CH6, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA2_CH7, 13u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, DMA2_CH8, 13u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA1_CH1, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA1_CH2, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA1_CH3, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA1_CH4, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA1_CH5, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA1_CH6, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA1_CH7, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA1_CH8, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA2_CH1, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA2_CH2, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA2_CH3, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA2_CH4, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA2_CH5, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA2_CH6, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA2_CH7, 14u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, DMA2_CH8, 14u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA1_CH1, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA1_CH2, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA1_CH3, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA1_CH4, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA1_CH5, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA1_CH6, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA1_CH7, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA1_CH8, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA2_CH1, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA2_CH2, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA2_CH3, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA2_CH4, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA2_CH5, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA2_CH6, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA2_CH7, 15u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, DMA2_CH8, 15u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA1_CH1, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA1_CH2, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA1_CH3, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA1_CH4, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA1_CH5, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA1_CH6, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA1_CH7, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA1_CH8, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH1, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH2, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH3, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH4, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH5, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH6, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH7, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM1, DMA2_CH8, 42u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA1_CH1, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA1_CH2, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA1_CH3, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA1_CH4, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA1_CH5, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA1_CH6, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA1_CH7, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA1_CH8, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA2_CH1, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA2_CH2, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA2_CH3, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA2_CH4, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA2_CH5, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA2_CH6, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA2_CH7, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM1, DMA2_CH8, 43u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA1_CH1, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA1_CH2, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA1_CH3, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA1_CH4, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA1_CH5, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA1_CH6, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA1_CH7, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA1_CH8, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA2_CH1, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA2_CH2, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA2_CH3, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA2_CH4, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA2_CH5, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA2_CH6, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA2_CH7, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM1, DMA2_CH8, 44u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA1_CH1, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA1_CH2, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA1_CH3, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA1_CH4, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA1_CH5, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA1_CH6, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA1_CH7, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA1_CH8, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA2_CH1, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA2_CH2, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA2_CH3, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA2_CH4, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA2_CH5, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA2_CH6, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA2_CH7, 45u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM1, DMA2_CH8, 45u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA1_CH1, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA1_CH2, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA1_CH3, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA1_CH4, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA1_CH5, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA1_CH6, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA1_CH7, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA1_CH8, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA2_CH1, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA2_CH2, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA2_CH3, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA2_CH4, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA2_CH5, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA2_CH6, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA2_CH7, 46u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM1, DMA2_CH8, 46u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA1_CH1, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA1_CH2, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA1_CH3, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA1_CH4, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA1_CH5, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA1_CH6, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA1_CH7, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA1_CH8, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA2_CH1, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA2_CH2, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA2_CH3, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA2_CH4, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA2_CH5, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA2_CH6, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA2_CH7, 78u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM15, DMA2_CH8, 78u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA1_CH1, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA1_CH2, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA1_CH3, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA1_CH4, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA1_CH5, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA1_CH6, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA1_CH7, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA1_CH8, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA2_CH1, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA2_CH2, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA2_CH3, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA2_CH4, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA2_CH5, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA2_CH6, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA2_CH7, 79u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM15, DMA2_CH8, 79u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA1_CH1, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA1_CH2, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA1_CH3, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA1_CH4, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA1_CH5, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA1_CH6, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA1_CH7, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA1_CH8, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA2_CH1, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA2_CH2, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA2_CH3, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA2_CH4, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA2_CH5, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA2_CH6, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA2_CH7, 82u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM16, DMA2_CH8, 82u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA1_CH1, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA1_CH2, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA1_CH3, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA1_CH4, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA1_CH5, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA1_CH6, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA1_CH7, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA1_CH8, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA2_CH1, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA2_CH2, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA2_CH3, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA2_CH4, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA2_CH5, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA2_CH6, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA2_CH7, 83u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM16, DMA2_CH8, 83u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA1_CH1, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA1_CH2, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA1_CH3, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA1_CH4, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA1_CH5, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA1_CH6, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA1_CH7, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA1_CH8, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA2_CH1, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA2_CH2, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA2_CH3, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA2_CH4, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA2_CH5, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA2_CH6, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA2_CH7, 84u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM17, DMA2_CH8, 84u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA1_CH1, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA1_CH2, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA1_CH3, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA1_CH4, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA1_CH5, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA1_CH6, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA1_CH7, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA1_CH8, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA2_CH1, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA2_CH2, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA2_CH3, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA2_CH4, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA2_CH5, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA2_CH6, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA2_CH7, 85u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM17, DMA2_CH8, 85u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA1_CH1, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA1_CH2, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA1_CH3, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA1_CH4, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA1_CH5, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA1_CH6, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA1_CH7, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA1_CH8, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA2_CH1, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA2_CH2, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA2_CH3, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA2_CH4, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA2_CH5, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA2_CH6, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA2_CH7, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM2, DMA2_CH8, 56u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA1_CH1, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA1_CH2, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA1_CH3, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA1_CH4, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA1_CH5, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA1_CH6, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA1_CH7, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA1_CH8, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA2_CH1, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA2_CH2, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA2_CH3, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA2_CH4, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA2_CH5, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA2_CH6, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA2_CH7, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM2, DMA2_CH8, 57u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA1_CH1, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA1_CH2, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA1_CH3, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA1_CH4, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA1_CH5, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA1_CH6, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA1_CH7, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA1_CH8, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA2_CH1, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA2_CH2, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA2_CH3, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA2_CH4, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA2_CH5, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA2_CH6, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA2_CH7, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM2, DMA2_CH8, 58u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA1_CH1, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA1_CH2, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA1_CH3, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA1_CH4, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA1_CH5, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA1_CH6, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA1_CH7, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA1_CH8, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA2_CH1, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA2_CH2, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA2_CH3, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA2_CH4, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA2_CH5, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA2_CH6, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA2_CH7, 59u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM2, DMA2_CH8, 59u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA1_CH1, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA1_CH2, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA1_CH3, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA1_CH4, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA1_CH5, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA1_CH6, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA1_CH7, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA1_CH8, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA2_CH1, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA2_CH2, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA2_CH3, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA2_CH4, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA2_CH5, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA2_CH6, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA2_CH7, 60u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM2, DMA2_CH8, 60u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA1_CH1, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA1_CH2, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA1_CH3, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA1_CH4, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA1_CH5, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA1_CH6, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA1_CH7, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA1_CH8, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA2_CH1, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA2_CH2, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA2_CH3, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA2_CH4, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA2_CH5, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA2_CH6, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA2_CH7, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM20, DMA2_CH8, 86u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA1_CH1, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA1_CH2, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA1_CH3, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA1_CH4, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA1_CH5, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA1_CH6, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA1_CH7, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA1_CH8, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA2_CH1, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA2_CH2, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA2_CH3, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA2_CH4, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA2_CH5, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA2_CH6, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA2_CH7, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM20, DMA2_CH8, 87u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA1_CH1, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA1_CH2, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA1_CH3, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA1_CH4, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA1_CH5, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA1_CH6, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA1_CH7, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA1_CH8, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA2_CH1, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA2_CH2, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA2_CH3, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA2_CH4, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA2_CH5, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA2_CH6, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA2_CH7, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM20, DMA2_CH8, 88u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA1_CH1, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA1_CH2, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA1_CH3, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA1_CH4, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA1_CH5, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA1_CH6, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA1_CH7, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA1_CH8, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA2_CH1, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA2_CH2, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA2_CH3, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA2_CH4, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA2_CH5, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA2_CH6, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA2_CH7, 89u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM20, DMA2_CH8, 89u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA1_CH1, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA1_CH2, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA1_CH3, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA1_CH4, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA1_CH5, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA1_CH6, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA1_CH7, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA1_CH8, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA2_CH1, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA2_CH2, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA2_CH3, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA2_CH4, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA2_CH5, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA2_CH6, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA2_CH7, 90u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM20, DMA2_CH8, 90u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA1_CH1, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA1_CH2, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA1_CH3, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA1_CH4, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA1_CH5, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA1_CH6, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA1_CH7, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA1_CH8, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA2_CH1, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA2_CH2, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA2_CH3, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA2_CH4, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA2_CH5, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA2_CH6, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA2_CH7, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM3, DMA2_CH8, 61u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA1_CH1, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA1_CH2, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA1_CH3, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA1_CH4, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA1_CH5, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA1_CH6, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA1_CH7, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA1_CH8, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA2_CH1, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA2_CH2, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA2_CH3, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA2_CH4, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA2_CH5, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA2_CH6, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA2_CH7, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM3, DMA2_CH8, 62u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA1_CH1, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA1_CH2, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA1_CH3, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA1_CH4, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA1_CH5, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA1_CH6, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA1_CH7, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA1_CH8, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA2_CH1, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA2_CH2, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA2_CH3, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA2_CH4, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA2_CH5, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA2_CH6, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA2_CH7, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM3, DMA2_CH8, 63u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA1_CH1, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA1_CH2, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA1_CH3, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA1_CH4, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA1_CH5, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA1_CH6, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA1_CH7, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA1_CH8, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA2_CH1, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA2_CH2, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA2_CH3, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA2_CH4, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA2_CH5, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA2_CH6, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA2_CH7, 64u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM3, DMA2_CH8, 64u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA1_CH1, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA1_CH2, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA1_CH3, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA1_CH4, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA1_CH5, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA1_CH6, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA1_CH7, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA1_CH8, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA2_CH1, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA2_CH2, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA2_CH3, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA2_CH4, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA2_CH5, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA2_CH6, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA2_CH7, 65u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM3, DMA2_CH8, 65u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA1_CH1, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA1_CH2, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA1_CH3, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA1_CH4, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA1_CH5, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA1_CH6, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA1_CH7, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA1_CH8, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA2_CH1, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA2_CH2, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA2_CH3, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA2_CH4, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA2_CH5, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA2_CH6, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA2_CH7, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM4, DMA2_CH8, 67u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA1_CH1, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA1_CH2, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA1_CH3, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA1_CH4, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA1_CH5, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA1_CH6, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA1_CH7, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA1_CH8, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA2_CH1, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA2_CH2, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA2_CH3, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA2_CH4, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA2_CH5, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA2_CH6, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA2_CH7, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM4, DMA2_CH8, 68u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA1_CH1, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA1_CH2, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA1_CH3, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA1_CH4, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA1_CH5, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA1_CH6, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA1_CH7, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA1_CH8, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA2_CH1, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA2_CH2, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA2_CH3, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA2_CH4, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA2_CH5, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA2_CH6, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA2_CH7, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM4, DMA2_CH8, 69u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA1_CH1, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA1_CH2, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA1_CH3, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA1_CH4, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA1_CH5, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA1_CH6, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA1_CH7, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA1_CH8, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA2_CH1, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA2_CH2, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA2_CH3, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA2_CH4, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA2_CH5, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA2_CH6, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA2_CH7, 70u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM4, DMA2_CH8, 70u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA1_CH1, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA1_CH2, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA1_CH3, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA1_CH4, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA1_CH5, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA1_CH6, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA1_CH7, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA1_CH8, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA2_CH1, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA2_CH2, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA2_CH3, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA2_CH4, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA2_CH5, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA2_CH6, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA2_CH7, 71u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM4, DMA2_CH8, 71u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA1_CH1, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA1_CH2, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA1_CH3, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA1_CH4, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA1_CH5, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA1_CH6, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA1_CH7, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA1_CH8, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA2_CH1, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA2_CH2, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA2_CH3, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA2_CH4, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA2_CH5, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA2_CH6, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA2_CH7, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM5, DMA2_CH8, 72u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA1_CH1, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA1_CH2, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA1_CH3, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA1_CH4, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA1_CH5, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA1_CH6, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA1_CH7, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA1_CH8, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA2_CH1, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA2_CH2, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA2_CH3, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA2_CH4, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA2_CH5, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA2_CH6, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA2_CH7, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM5, DMA2_CH8, 73u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA1_CH1, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA1_CH2, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA1_CH3, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA1_CH4, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA1_CH5, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA1_CH6, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA1_CH7, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA1_CH8, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA2_CH1, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA2_CH2, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA2_CH3, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA2_CH4, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA2_CH5, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA2_CH6, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA2_CH7, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM5, DMA2_CH8, 74u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA1_CH1, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA1_CH2, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA1_CH3, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA1_CH4, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA1_CH5, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA1_CH6, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA1_CH7, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA1_CH8, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA2_CH1, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA2_CH2, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA2_CH3, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA2_CH4, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA2_CH5, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA2_CH6, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA2_CH7, 75u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM5, DMA2_CH8, 75u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA1_CH1, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA1_CH2, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA1_CH3, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA1_CH4, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA1_CH5, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA1_CH6, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA1_CH7, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA1_CH8, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA2_CH1, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA2_CH2, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA2_CH3, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA2_CH4, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA2_CH5, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA2_CH6, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA2_CH7, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM5, DMA2_CH8, 76u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA1_CH1, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA1_CH2, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA1_CH3, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA1_CH4, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA1_CH5, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA1_CH6, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA1_CH7, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA1_CH8, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA2_CH1, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA2_CH2, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA2_CH3, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA2_CH4, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA2_CH5, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA2_CH6, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA2_CH7, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM6, DMA2_CH8, 8u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA1_CH1, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA1_CH2, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA1_CH3, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA1_CH4, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA1_CH5, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA1_CH6, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA1_CH7, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA1_CH8, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA2_CH1, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA2_CH2, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA2_CH3, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA2_CH4, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA2_CH5, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA2_CH6, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA2_CH7, 9u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM7, DMA2_CH8, 9u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA1_CH1, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA1_CH2, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA1_CH3, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA1_CH4, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA1_CH5, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA1_CH6, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA1_CH7, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA1_CH8, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA2_CH1, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA2_CH2, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA2_CH3, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA2_CH4, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA2_CH5, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA2_CH6, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA2_CH7, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch1>, TIM8, DMA2_CH8, 49u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA1_CH1, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA1_CH2, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA1_CH3, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA1_CH4, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA1_CH5, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA1_CH6, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA1_CH7, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA1_CH8, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA2_CH1, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA2_CH2, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA2_CH3, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA2_CH4, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA2_CH5, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA2_CH6, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA2_CH7, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch2>, TIM8, DMA2_CH8, 50u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA1_CH1, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA1_CH2, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA1_CH3, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA1_CH4, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA1_CH5, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA1_CH6, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA1_CH7, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA1_CH8, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA2_CH1, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA2_CH2, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA2_CH3, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA2_CH4, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA2_CH5, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA2_CH6, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA2_CH7, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch3>, TIM8, DMA2_CH8, 51u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA1_CH1, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA1_CH2, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA1_CH3, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA1_CH4, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA1_CH5, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA1_CH6, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA1_CH7, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA1_CH8, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA2_CH1, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA2_CH2, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA2_CH3, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA2_CH4, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA2_CH5, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA2_CH6, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA2_CH7, 52u8, {});
dma_trait_impl!(crate::timer::Dma<Ch4>, TIM8, DMA2_CH8, 52u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA1_CH1, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA1_CH2, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA1_CH3, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA1_CH4, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA1_CH5, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA1_CH6, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA1_CH7, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA1_CH8, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA2_CH1, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA2_CH2, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA2_CH3, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA2_CH4, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA2_CH5, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA2_CH6, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA2_CH7, 53u8, {});
dma_trait_impl!(crate::timer::UpDma, TIM8, DMA2_CH8, 53u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA1_CH1, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA1_CH2, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA1_CH3, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA1_CH4, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA1_CH5, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA1_CH6, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA1_CH7, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA1_CH8, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA2_CH1, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA2_CH2, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA2_CH3, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA2_CH4, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA2_CH5, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA2_CH6, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA2_CH7, 30u8, {});
dma_trait_impl!(crate::usart::RxDma, UART4, DMA2_CH8, 30u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA1_CH1, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA1_CH2, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA1_CH3, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA1_CH4, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA1_CH5, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA1_CH6, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA1_CH7, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA1_CH8, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA2_CH1, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA2_CH2, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA2_CH3, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA2_CH4, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA2_CH5, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA2_CH6, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA2_CH7, 31u8, {});
dma_trait_impl!(crate::usart::TxDma, UART4, DMA2_CH8, 31u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA1_CH1, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA1_CH2, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA1_CH3, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA1_CH4, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA1_CH5, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA1_CH6, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA1_CH7, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA1_CH8, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA2_CH1, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA2_CH2, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA2_CH3, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA2_CH4, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA2_CH5, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA2_CH6, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA2_CH7, 32u8, {});
dma_trait_impl!(crate::usart::RxDma, UART5, DMA2_CH8, 32u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA1_CH1, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA1_CH2, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA1_CH3, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA1_CH4, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA1_CH5, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA1_CH6, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA1_CH7, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA1_CH8, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA2_CH1, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA2_CH2, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA2_CH3, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA2_CH4, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA2_CH5, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA2_CH6, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA2_CH7, 33u8, {});
dma_trait_impl!(crate::usart::TxDma, UART5, DMA2_CH8, 33u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA1_CH1, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA1_CH2, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA1_CH3, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA1_CH4, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA1_CH5, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA1_CH6, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA1_CH7, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA1_CH8, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA2_CH1, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA2_CH2, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA2_CH3, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA2_CH4, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA2_CH5, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA2_CH6, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA2_CH7, 114u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, DMA2_CH8, 114u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA1_CH1, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA1_CH2, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA1_CH3, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA1_CH4, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA1_CH5, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA1_CH6, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA1_CH7, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA1_CH8, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA2_CH1, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA2_CH2, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA2_CH3, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA2_CH4, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA2_CH5, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA2_CH6, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA2_CH7, 115u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, DMA2_CH8, 115u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA1_CH1, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA1_CH2, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA1_CH3, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA1_CH4, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA1_CH5, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA1_CH6, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA1_CH7, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA1_CH8, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA2_CH1, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA2_CH2, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA2_CH3, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA2_CH4, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA2_CH5, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA2_CH6, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA2_CH7, 24u8, {});
dma_trait_impl!(crate::usart::RxDma, USART1, DMA2_CH8, 24u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA1_CH1, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA1_CH2, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA1_CH3, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA1_CH4, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA1_CH5, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA1_CH6, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA1_CH7, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA1_CH8, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA2_CH1, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA2_CH2, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA2_CH3, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA2_CH4, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA2_CH5, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA2_CH6, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA2_CH7, 25u8, {});
dma_trait_impl!(crate::usart::TxDma, USART1, DMA2_CH8, 25u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA1_CH1, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA1_CH2, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA1_CH3, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA1_CH4, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA1_CH5, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA1_CH6, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA1_CH7, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA1_CH8, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA2_CH1, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA2_CH2, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA2_CH3, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA2_CH4, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA2_CH5, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA2_CH6, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA2_CH7, 26u8, {});
dma_trait_impl!(crate::usart::RxDma, USART2, DMA2_CH8, 26u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA1_CH1, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA1_CH2, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA1_CH3, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA1_CH4, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA1_CH5, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA1_CH6, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA1_CH7, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA1_CH8, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA2_CH1, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA2_CH2, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA2_CH3, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA2_CH4, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA2_CH5, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA2_CH6, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA2_CH7, 27u8, {});
dma_trait_impl!(crate::usart::TxDma, USART2, DMA2_CH8, 27u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA1_CH1, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA1_CH2, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA1_CH3, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA1_CH4, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA1_CH5, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA1_CH6, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA1_CH7, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA1_CH8, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA2_CH1, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA2_CH2, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA2_CH3, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA2_CH4, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA2_CH5, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA2_CH6, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA2_CH7, 28u8, {});
dma_trait_impl!(crate::usart::RxDma, USART3, DMA2_CH8, 28u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA1_CH1, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA1_CH2, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA1_CH3, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA1_CH4, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA1_CH5, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA1_CH6, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA1_CH7, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA1_CH8, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA2_CH1, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA2_CH2, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA2_CH3, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA2_CH4, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA2_CH5, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA2_CH6, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA2_CH7, 29u8, {});
dma_trait_impl!(crate::usart::TxDma, USART3, DMA2_CH8, 29u8, {});
pub mod triggers {
    #[allow(non_camel_case_types)]
    pub struct EXTI10_TRG;
    #[allow(non_camel_case_types)]
    pub struct EXTI11_TRG;
    #[allow(non_camel_case_types)]
    pub struct EXTI15_TRG;
    #[allow(non_camel_case_types)]
    pub struct EXTI2_TRG;
    #[allow(non_camel_case_types)]
    pub struct EXTI3_TRG;
    #[allow(non_camel_case_types)]
    pub struct EXTI9_TRG;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_ADC_TRG1;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_ADC_TRG10;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_ADC_TRG2;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_ADC_TRG3;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_ADC_TRG4;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_ADC_TRG5;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_ADC_TRG6;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_ADC_TRG7;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_ADC_TRG8;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_ADC_TRG9;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_RESET_TRG1;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_RESET_TRG2;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_RESET_TRG3;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_RESET_TRG4;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_RESET_TRG5;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_RESET_TRG6;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_STEP_TRG1;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_STEP_TRG2;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_STEP_TRG3;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_STEP_TRG4;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_STEP_TRG5;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_STEP_TRG6;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_TRG1;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_TRG2;
    #[allow(non_camel_case_types)]
    pub struct HRTIM_DAC_TRG3;
    #[allow(non_camel_case_types)]
    pub struct LPTIMOUT;
    #[allow(non_camel_case_types)]
    pub struct TIM15_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM16_CC1;
    #[allow(non_camel_case_types)]
    pub struct TIM1_CC1;
    #[allow(non_camel_case_types)]
    pub struct TIM1_CC2;
    #[allow(non_camel_case_types)]
    pub struct TIM1_CC3;
    #[allow(non_camel_case_types)]
    pub struct TIM1_CC4;
    #[allow(non_camel_case_types)]
    pub struct TIM1_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM1_TRGO2;
    #[allow(non_camel_case_types)]
    pub struct TIM20_CC1;
    #[allow(non_camel_case_types)]
    pub struct TIM20_CC2;
    #[allow(non_camel_case_types)]
    pub struct TIM20_CC3;
    #[allow(non_camel_case_types)]
    pub struct TIM20_CC4;
    #[allow(non_camel_case_types)]
    pub struct TIM20_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM20_TRGO2;
    #[allow(non_camel_case_types)]
    pub struct TIM2_CC1;
    #[allow(non_camel_case_types)]
    pub struct TIM2_CC2;
    #[allow(non_camel_case_types)]
    pub struct TIM2_CC3;
    #[allow(non_camel_case_types)]
    pub struct TIM2_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM3_CC1;
    #[allow(non_camel_case_types)]
    pub struct TIM3_CC3;
    #[allow(non_camel_case_types)]
    pub struct TIM3_CC4;
    #[allow(non_camel_case_types)]
    pub struct TIM3_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM4_CC1;
    #[allow(non_camel_case_types)]
    pub struct TIM4_CC3;
    #[allow(non_camel_case_types)]
    pub struct TIM4_CC4;
    #[allow(non_camel_case_types)]
    pub struct TIM4_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM6_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM7_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM8_CC1;
    #[allow(non_camel_case_types)]
    pub struct TIM8_CC2;
    #[allow(non_camel_case_types)]
    pub struct TIM8_CC4;
    #[allow(non_camel_case_types)]
    pub struct TIM8_TRGO;
    #[allow(non_camel_case_types)]
    pub struct TIM8_TRGO2;
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Hpre {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Hpre::DIV1 => 1u32,
            crate::pac::rcc::vals::Hpre::DIV2 => 2u32,
            crate::pac::rcc::vals::Hpre::DIV4 => 4u32,
            crate::pac::rcc::vals::Hpre::DIV8 => 8u32,
            crate::pac::rcc::vals::Hpre::DIV16 => 16u32,
            crate::pac::rcc::vals::Hpre::DIV64 => 64u32,
            crate::pac::rcc::vals::Hpre::DIV128 => 128u32,
            crate::pac::rcc::vals::Hpre::DIV256 => 256u32,
            crate::pac::rcc::vals::Hpre::DIV512 => 512u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Hpre::DIV1 => 1u32,
            crate::pac::rcc::vals::Hpre::DIV2 => 1u32,
            crate::pac::rcc::vals::Hpre::DIV4 => 1u32,
            crate::pac::rcc::vals::Hpre::DIV8 => 1u32,
            crate::pac::rcc::vals::Hpre::DIV16 => 1u32,
            crate::pac::rcc::vals::Hpre::DIV64 => 1u32,
            crate::pac::rcc::vals::Hpre::DIV128 => 1u32,
            crate::pac::rcc::vals::Hpre::DIV256 => 1u32,
            crate::pac::rcc::vals::Hpre::DIV512 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Mcopre {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Mcopre::DIV1 => 1u32,
            crate::pac::rcc::vals::Mcopre::DIV2 => 2u32,
            crate::pac::rcc::vals::Mcopre::DIV4 => 4u32,
            crate::pac::rcc::vals::Mcopre::DIV8 => 8u32,
            crate::pac::rcc::vals::Mcopre::DIV16 => 16u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Mcopre::DIV1 => 1u32,
            crate::pac::rcc::vals::Mcopre::DIV2 => 1u32,
            crate::pac::rcc::vals::Mcopre::DIV4 => 1u32,
            crate::pac::rcc::vals::Mcopre::DIV8 => 1u32,
            crate::pac::rcc::vals::Mcopre::DIV16 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Pllm {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllm::DIV1 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV2 => 2u32,
            crate::pac::rcc::vals::Pllm::DIV3 => 3u32,
            crate::pac::rcc::vals::Pllm::DIV4 => 4u32,
            crate::pac::rcc::vals::Pllm::DIV5 => 5u32,
            crate::pac::rcc::vals::Pllm::DIV6 => 6u32,
            crate::pac::rcc::vals::Pllm::DIV7 => 7u32,
            crate::pac::rcc::vals::Pllm::DIV8 => 8u32,
            crate::pac::rcc::vals::Pllm::DIV9 => 9u32,
            crate::pac::rcc::vals::Pllm::DIV10 => 10u32,
            crate::pac::rcc::vals::Pllm::DIV11 => 11u32,
            crate::pac::rcc::vals::Pllm::DIV12 => 12u32,
            crate::pac::rcc::vals::Pllm::DIV13 => 13u32,
            crate::pac::rcc::vals::Pllm::DIV14 => 14u32,
            crate::pac::rcc::vals::Pllm::DIV15 => 15u32,
            crate::pac::rcc::vals::Pllm::DIV16 => 16u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllm::DIV1 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV2 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV3 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV4 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV5 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV6 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV7 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV8 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV9 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV10 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV11 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV12 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV13 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV14 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV15 => 1u32,
            crate::pac::rcc::vals::Pllm::DIV16 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Plln {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Plln::MUL8 => 8u32,
            crate::pac::rcc::vals::Plln::MUL9 => 9u32,
            crate::pac::rcc::vals::Plln::MUL10 => 10u32,
            crate::pac::rcc::vals::Plln::MUL11 => 11u32,
            crate::pac::rcc::vals::Plln::MUL12 => 12u32,
            crate::pac::rcc::vals::Plln::MUL13 => 13u32,
            crate::pac::rcc::vals::Plln::MUL14 => 14u32,
            crate::pac::rcc::vals::Plln::MUL15 => 15u32,
            crate::pac::rcc::vals::Plln::MUL16 => 16u32,
            crate::pac::rcc::vals::Plln::MUL17 => 17u32,
            crate::pac::rcc::vals::Plln::MUL18 => 18u32,
            crate::pac::rcc::vals::Plln::MUL19 => 19u32,
            crate::pac::rcc::vals::Plln::MUL20 => 20u32,
            crate::pac::rcc::vals::Plln::MUL21 => 21u32,
            crate::pac::rcc::vals::Plln::MUL22 => 22u32,
            crate::pac::rcc::vals::Plln::MUL23 => 23u32,
            crate::pac::rcc::vals::Plln::MUL24 => 24u32,
            crate::pac::rcc::vals::Plln::MUL25 => 25u32,
            crate::pac::rcc::vals::Plln::MUL26 => 26u32,
            crate::pac::rcc::vals::Plln::MUL27 => 27u32,
            crate::pac::rcc::vals::Plln::MUL28 => 28u32,
            crate::pac::rcc::vals::Plln::MUL29 => 29u32,
            crate::pac::rcc::vals::Plln::MUL30 => 30u32,
            crate::pac::rcc::vals::Plln::MUL31 => 31u32,
            crate::pac::rcc::vals::Plln::MUL32 => 32u32,
            crate::pac::rcc::vals::Plln::MUL33 => 33u32,
            crate::pac::rcc::vals::Plln::MUL34 => 34u32,
            crate::pac::rcc::vals::Plln::MUL35 => 35u32,
            crate::pac::rcc::vals::Plln::MUL36 => 36u32,
            crate::pac::rcc::vals::Plln::MUL37 => 37u32,
            crate::pac::rcc::vals::Plln::MUL38 => 38u32,
            crate::pac::rcc::vals::Plln::MUL39 => 39u32,
            crate::pac::rcc::vals::Plln::MUL40 => 40u32,
            crate::pac::rcc::vals::Plln::MUL41 => 41u32,
            crate::pac::rcc::vals::Plln::MUL42 => 42u32,
            crate::pac::rcc::vals::Plln::MUL43 => 43u32,
            crate::pac::rcc::vals::Plln::MUL44 => 44u32,
            crate::pac::rcc::vals::Plln::MUL45 => 45u32,
            crate::pac::rcc::vals::Plln::MUL46 => 46u32,
            crate::pac::rcc::vals::Plln::MUL47 => 47u32,
            crate::pac::rcc::vals::Plln::MUL48 => 48u32,
            crate::pac::rcc::vals::Plln::MUL49 => 49u32,
            crate::pac::rcc::vals::Plln::MUL50 => 50u32,
            crate::pac::rcc::vals::Plln::MUL51 => 51u32,
            crate::pac::rcc::vals::Plln::MUL52 => 52u32,
            crate::pac::rcc::vals::Plln::MUL53 => 53u32,
            crate::pac::rcc::vals::Plln::MUL54 => 54u32,
            crate::pac::rcc::vals::Plln::MUL55 => 55u32,
            crate::pac::rcc::vals::Plln::MUL56 => 56u32,
            crate::pac::rcc::vals::Plln::MUL57 => 57u32,
            crate::pac::rcc::vals::Plln::MUL58 => 58u32,
            crate::pac::rcc::vals::Plln::MUL59 => 59u32,
            crate::pac::rcc::vals::Plln::MUL60 => 60u32,
            crate::pac::rcc::vals::Plln::MUL61 => 61u32,
            crate::pac::rcc::vals::Plln::MUL62 => 62u32,
            crate::pac::rcc::vals::Plln::MUL63 => 63u32,
            crate::pac::rcc::vals::Plln::MUL64 => 64u32,
            crate::pac::rcc::vals::Plln::MUL65 => 65u32,
            crate::pac::rcc::vals::Plln::MUL66 => 66u32,
            crate::pac::rcc::vals::Plln::MUL67 => 67u32,
            crate::pac::rcc::vals::Plln::MUL68 => 68u32,
            crate::pac::rcc::vals::Plln::MUL69 => 69u32,
            crate::pac::rcc::vals::Plln::MUL70 => 70u32,
            crate::pac::rcc::vals::Plln::MUL71 => 71u32,
            crate::pac::rcc::vals::Plln::MUL72 => 72u32,
            crate::pac::rcc::vals::Plln::MUL73 => 73u32,
            crate::pac::rcc::vals::Plln::MUL74 => 74u32,
            crate::pac::rcc::vals::Plln::MUL75 => 75u32,
            crate::pac::rcc::vals::Plln::MUL76 => 76u32,
            crate::pac::rcc::vals::Plln::MUL77 => 77u32,
            crate::pac::rcc::vals::Plln::MUL78 => 78u32,
            crate::pac::rcc::vals::Plln::MUL79 => 79u32,
            crate::pac::rcc::vals::Plln::MUL80 => 80u32,
            crate::pac::rcc::vals::Plln::MUL81 => 81u32,
            crate::pac::rcc::vals::Plln::MUL82 => 82u32,
            crate::pac::rcc::vals::Plln::MUL83 => 83u32,
            crate::pac::rcc::vals::Plln::MUL84 => 84u32,
            crate::pac::rcc::vals::Plln::MUL85 => 85u32,
            crate::pac::rcc::vals::Plln::MUL86 => 86u32,
            crate::pac::rcc::vals::Plln::MUL87 => 87u32,
            crate::pac::rcc::vals::Plln::MUL88 => 88u32,
            crate::pac::rcc::vals::Plln::MUL89 => 89u32,
            crate::pac::rcc::vals::Plln::MUL90 => 90u32,
            crate::pac::rcc::vals::Plln::MUL91 => 91u32,
            crate::pac::rcc::vals::Plln::MUL92 => 92u32,
            crate::pac::rcc::vals::Plln::MUL93 => 93u32,
            crate::pac::rcc::vals::Plln::MUL94 => 94u32,
            crate::pac::rcc::vals::Plln::MUL95 => 95u32,
            crate::pac::rcc::vals::Plln::MUL96 => 96u32,
            crate::pac::rcc::vals::Plln::MUL97 => 97u32,
            crate::pac::rcc::vals::Plln::MUL98 => 98u32,
            crate::pac::rcc::vals::Plln::MUL99 => 99u32,
            crate::pac::rcc::vals::Plln::MUL100 => 100u32,
            crate::pac::rcc::vals::Plln::MUL101 => 101u32,
            crate::pac::rcc::vals::Plln::MUL102 => 102u32,
            crate::pac::rcc::vals::Plln::MUL103 => 103u32,
            crate::pac::rcc::vals::Plln::MUL104 => 104u32,
            crate::pac::rcc::vals::Plln::MUL105 => 105u32,
            crate::pac::rcc::vals::Plln::MUL106 => 106u32,
            crate::pac::rcc::vals::Plln::MUL107 => 107u32,
            crate::pac::rcc::vals::Plln::MUL108 => 108u32,
            crate::pac::rcc::vals::Plln::MUL109 => 109u32,
            crate::pac::rcc::vals::Plln::MUL110 => 110u32,
            crate::pac::rcc::vals::Plln::MUL111 => 111u32,
            crate::pac::rcc::vals::Plln::MUL112 => 112u32,
            crate::pac::rcc::vals::Plln::MUL113 => 113u32,
            crate::pac::rcc::vals::Plln::MUL114 => 114u32,
            crate::pac::rcc::vals::Plln::MUL115 => 115u32,
            crate::pac::rcc::vals::Plln::MUL116 => 116u32,
            crate::pac::rcc::vals::Plln::MUL117 => 117u32,
            crate::pac::rcc::vals::Plln::MUL118 => 118u32,
            crate::pac::rcc::vals::Plln::MUL119 => 119u32,
            crate::pac::rcc::vals::Plln::MUL120 => 120u32,
            crate::pac::rcc::vals::Plln::MUL121 => 121u32,
            crate::pac::rcc::vals::Plln::MUL122 => 122u32,
            crate::pac::rcc::vals::Plln::MUL123 => 123u32,
            crate::pac::rcc::vals::Plln::MUL124 => 124u32,
            crate::pac::rcc::vals::Plln::MUL125 => 125u32,
            crate::pac::rcc::vals::Plln::MUL126 => 126u32,
            crate::pac::rcc::vals::Plln::MUL127 => 127u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Plln::MUL8 => 1u32,
            crate::pac::rcc::vals::Plln::MUL9 => 1u32,
            crate::pac::rcc::vals::Plln::MUL10 => 1u32,
            crate::pac::rcc::vals::Plln::MUL11 => 1u32,
            crate::pac::rcc::vals::Plln::MUL12 => 1u32,
            crate::pac::rcc::vals::Plln::MUL13 => 1u32,
            crate::pac::rcc::vals::Plln::MUL14 => 1u32,
            crate::pac::rcc::vals::Plln::MUL15 => 1u32,
            crate::pac::rcc::vals::Plln::MUL16 => 1u32,
            crate::pac::rcc::vals::Plln::MUL17 => 1u32,
            crate::pac::rcc::vals::Plln::MUL18 => 1u32,
            crate::pac::rcc::vals::Plln::MUL19 => 1u32,
            crate::pac::rcc::vals::Plln::MUL20 => 1u32,
            crate::pac::rcc::vals::Plln::MUL21 => 1u32,
            crate::pac::rcc::vals::Plln::MUL22 => 1u32,
            crate::pac::rcc::vals::Plln::MUL23 => 1u32,
            crate::pac::rcc::vals::Plln::MUL24 => 1u32,
            crate::pac::rcc::vals::Plln::MUL25 => 1u32,
            crate::pac::rcc::vals::Plln::MUL26 => 1u32,
            crate::pac::rcc::vals::Plln::MUL27 => 1u32,
            crate::pac::rcc::vals::Plln::MUL28 => 1u32,
            crate::pac::rcc::vals::Plln::MUL29 => 1u32,
            crate::pac::rcc::vals::Plln::MUL30 => 1u32,
            crate::pac::rcc::vals::Plln::MUL31 => 1u32,
            crate::pac::rcc::vals::Plln::MUL32 => 1u32,
            crate::pac::rcc::vals::Plln::MUL33 => 1u32,
            crate::pac::rcc::vals::Plln::MUL34 => 1u32,
            crate::pac::rcc::vals::Plln::MUL35 => 1u32,
            crate::pac::rcc::vals::Plln::MUL36 => 1u32,
            crate::pac::rcc::vals::Plln::MUL37 => 1u32,
            crate::pac::rcc::vals::Plln::MUL38 => 1u32,
            crate::pac::rcc::vals::Plln::MUL39 => 1u32,
            crate::pac::rcc::vals::Plln::MUL40 => 1u32,
            crate::pac::rcc::vals::Plln::MUL41 => 1u32,
            crate::pac::rcc::vals::Plln::MUL42 => 1u32,
            crate::pac::rcc::vals::Plln::MUL43 => 1u32,
            crate::pac::rcc::vals::Plln::MUL44 => 1u32,
            crate::pac::rcc::vals::Plln::MUL45 => 1u32,
            crate::pac::rcc::vals::Plln::MUL46 => 1u32,
            crate::pac::rcc::vals::Plln::MUL47 => 1u32,
            crate::pac::rcc::vals::Plln::MUL48 => 1u32,
            crate::pac::rcc::vals::Plln::MUL49 => 1u32,
            crate::pac::rcc::vals::Plln::MUL50 => 1u32,
            crate::pac::rcc::vals::Plln::MUL51 => 1u32,
            crate::pac::rcc::vals::Plln::MUL52 => 1u32,
            crate::pac::rcc::vals::Plln::MUL53 => 1u32,
            crate::pac::rcc::vals::Plln::MUL54 => 1u32,
            crate::pac::rcc::vals::Plln::MUL55 => 1u32,
            crate::pac::rcc::vals::Plln::MUL56 => 1u32,
            crate::pac::rcc::vals::Plln::MUL57 => 1u32,
            crate::pac::rcc::vals::Plln::MUL58 => 1u32,
            crate::pac::rcc::vals::Plln::MUL59 => 1u32,
            crate::pac::rcc::vals::Plln::MUL60 => 1u32,
            crate::pac::rcc::vals::Plln::MUL61 => 1u32,
            crate::pac::rcc::vals::Plln::MUL62 => 1u32,
            crate::pac::rcc::vals::Plln::MUL63 => 1u32,
            crate::pac::rcc::vals::Plln::MUL64 => 1u32,
            crate::pac::rcc::vals::Plln::MUL65 => 1u32,
            crate::pac::rcc::vals::Plln::MUL66 => 1u32,
            crate::pac::rcc::vals::Plln::MUL67 => 1u32,
            crate::pac::rcc::vals::Plln::MUL68 => 1u32,
            crate::pac::rcc::vals::Plln::MUL69 => 1u32,
            crate::pac::rcc::vals::Plln::MUL70 => 1u32,
            crate::pac::rcc::vals::Plln::MUL71 => 1u32,
            crate::pac::rcc::vals::Plln::MUL72 => 1u32,
            crate::pac::rcc::vals::Plln::MUL73 => 1u32,
            crate::pac::rcc::vals::Plln::MUL74 => 1u32,
            crate::pac::rcc::vals::Plln::MUL75 => 1u32,
            crate::pac::rcc::vals::Plln::MUL76 => 1u32,
            crate::pac::rcc::vals::Plln::MUL77 => 1u32,
            crate::pac::rcc::vals::Plln::MUL78 => 1u32,
            crate::pac::rcc::vals::Plln::MUL79 => 1u32,
            crate::pac::rcc::vals::Plln::MUL80 => 1u32,
            crate::pac::rcc::vals::Plln::MUL81 => 1u32,
            crate::pac::rcc::vals::Plln::MUL82 => 1u32,
            crate::pac::rcc::vals::Plln::MUL83 => 1u32,
            crate::pac::rcc::vals::Plln::MUL84 => 1u32,
            crate::pac::rcc::vals::Plln::MUL85 => 1u32,
            crate::pac::rcc::vals::Plln::MUL86 => 1u32,
            crate::pac::rcc::vals::Plln::MUL87 => 1u32,
            crate::pac::rcc::vals::Plln::MUL88 => 1u32,
            crate::pac::rcc::vals::Plln::MUL89 => 1u32,
            crate::pac::rcc::vals::Plln::MUL90 => 1u32,
            crate::pac::rcc::vals::Plln::MUL91 => 1u32,
            crate::pac::rcc::vals::Plln::MUL92 => 1u32,
            crate::pac::rcc::vals::Plln::MUL93 => 1u32,
            crate::pac::rcc::vals::Plln::MUL94 => 1u32,
            crate::pac::rcc::vals::Plln::MUL95 => 1u32,
            crate::pac::rcc::vals::Plln::MUL96 => 1u32,
            crate::pac::rcc::vals::Plln::MUL97 => 1u32,
            crate::pac::rcc::vals::Plln::MUL98 => 1u32,
            crate::pac::rcc::vals::Plln::MUL99 => 1u32,
            crate::pac::rcc::vals::Plln::MUL100 => 1u32,
            crate::pac::rcc::vals::Plln::MUL101 => 1u32,
            crate::pac::rcc::vals::Plln::MUL102 => 1u32,
            crate::pac::rcc::vals::Plln::MUL103 => 1u32,
            crate::pac::rcc::vals::Plln::MUL104 => 1u32,
            crate::pac::rcc::vals::Plln::MUL105 => 1u32,
            crate::pac::rcc::vals::Plln::MUL106 => 1u32,
            crate::pac::rcc::vals::Plln::MUL107 => 1u32,
            crate::pac::rcc::vals::Plln::MUL108 => 1u32,
            crate::pac::rcc::vals::Plln::MUL109 => 1u32,
            crate::pac::rcc::vals::Plln::MUL110 => 1u32,
            crate::pac::rcc::vals::Plln::MUL111 => 1u32,
            crate::pac::rcc::vals::Plln::MUL112 => 1u32,
            crate::pac::rcc::vals::Plln::MUL113 => 1u32,
            crate::pac::rcc::vals::Plln::MUL114 => 1u32,
            crate::pac::rcc::vals::Plln::MUL115 => 1u32,
            crate::pac::rcc::vals::Plln::MUL116 => 1u32,
            crate::pac::rcc::vals::Plln::MUL117 => 1u32,
            crate::pac::rcc::vals::Plln::MUL118 => 1u32,
            crate::pac::rcc::vals::Plln::MUL119 => 1u32,
            crate::pac::rcc::vals::Plln::MUL120 => 1u32,
            crate::pac::rcc::vals::Plln::MUL121 => 1u32,
            crate::pac::rcc::vals::Plln::MUL122 => 1u32,
            crate::pac::rcc::vals::Plln::MUL123 => 1u32,
            crate::pac::rcc::vals::Plln::MUL124 => 1u32,
            crate::pac::rcc::vals::Plln::MUL125 => 1u32,
            crate::pac::rcc::vals::Plln::MUL126 => 1u32,
            crate::pac::rcc::vals::Plln::MUL127 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Pllp {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllp::DIV2 => 2u32,
            crate::pac::rcc::vals::Pllp::DIV3 => 3u32,
            crate::pac::rcc::vals::Pllp::DIV4 => 4u32,
            crate::pac::rcc::vals::Pllp::DIV5 => 5u32,
            crate::pac::rcc::vals::Pllp::DIV6 => 6u32,
            crate::pac::rcc::vals::Pllp::DIV7 => 7u32,
            crate::pac::rcc::vals::Pllp::DIV8 => 8u32,
            crate::pac::rcc::vals::Pllp::DIV9 => 9u32,
            crate::pac::rcc::vals::Pllp::DIV10 => 10u32,
            crate::pac::rcc::vals::Pllp::DIV11 => 11u32,
            crate::pac::rcc::vals::Pllp::DIV12 => 12u32,
            crate::pac::rcc::vals::Pllp::DIV13 => 13u32,
            crate::pac::rcc::vals::Pllp::DIV14 => 14u32,
            crate::pac::rcc::vals::Pllp::DIV15 => 15u32,
            crate::pac::rcc::vals::Pllp::DIV16 => 16u32,
            crate::pac::rcc::vals::Pllp::DIV17 => 17u32,
            crate::pac::rcc::vals::Pllp::DIV18 => 18u32,
            crate::pac::rcc::vals::Pllp::DIV19 => 19u32,
            crate::pac::rcc::vals::Pllp::DIV20 => 20u32,
            crate::pac::rcc::vals::Pllp::DIV21 => 21u32,
            crate::pac::rcc::vals::Pllp::DIV22 => 22u32,
            crate::pac::rcc::vals::Pllp::DIV23 => 23u32,
            crate::pac::rcc::vals::Pllp::DIV24 => 24u32,
            crate::pac::rcc::vals::Pllp::DIV25 => 25u32,
            crate::pac::rcc::vals::Pllp::DIV26 => 26u32,
            crate::pac::rcc::vals::Pllp::DIV27 => 27u32,
            crate::pac::rcc::vals::Pllp::DIV28 => 28u32,
            crate::pac::rcc::vals::Pllp::DIV29 => 29u32,
            crate::pac::rcc::vals::Pllp::DIV30 => 30u32,
            crate::pac::rcc::vals::Pllp::DIV31 => 31u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllp::DIV2 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV3 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV4 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV5 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV6 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV7 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV8 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV9 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV10 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV11 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV12 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV13 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV14 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV15 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV16 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV17 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV18 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV19 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV20 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV21 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV22 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV23 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV24 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV25 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV26 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV27 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV28 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV29 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV30 => 1u32,
            crate::pac::rcc::vals::Pllp::DIV31 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Pllq {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllq::DIV2 => 2u32,
            crate::pac::rcc::vals::Pllq::DIV4 => 4u32,
            crate::pac::rcc::vals::Pllq::DIV6 => 6u32,
            crate::pac::rcc::vals::Pllq::DIV8 => 8u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllq::DIV2 => 1u32,
            crate::pac::rcc::vals::Pllq::DIV4 => 1u32,
            crate::pac::rcc::vals::Pllq::DIV6 => 1u32,
            crate::pac::rcc::vals::Pllq::DIV8 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Pllr {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllr::DIV2 => 2u32,
            crate::pac::rcc::vals::Pllr::DIV4 => 4u32,
            crate::pac::rcc::vals::Pllr::DIV6 => 6u32,
            crate::pac::rcc::vals::Pllr::DIV8 => 8u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Pllr::DIV2 => 1u32,
            crate::pac::rcc::vals::Pllr::DIV4 => 1u32,
            crate::pac::rcc::vals::Pllr::DIV6 => 1u32,
            crate::pac::rcc::vals::Pllr::DIV8 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::rcc::vals::Ppre {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Ppre::DIV1 => 1u32,
            crate::pac::rcc::vals::Ppre::DIV2 => 2u32,
            crate::pac::rcc::vals::Ppre::DIV4 => 4u32,
            crate::pac::rcc::vals::Ppre::DIV8 => 8u32,
            crate::pac::rcc::vals::Ppre::DIV16 => 16u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::rcc::vals::Ppre::DIV1 => 1u32,
            crate::pac::rcc::vals::Ppre::DIV2 => 1u32,
            crate::pac::rcc::vals::Ppre::DIV4 => 1u32,
            crate::pac::rcc::vals::Ppre::DIV8 => 1u32,
            crate::pac::rcc::vals::Ppre::DIV16 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl crate::time::Prescaler for crate::pac::adccommon::vals::Presc {
    fn num(&self) -> u32 {
        match *self {
            crate::pac::adccommon::vals::Presc::DIV1 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV2 => 2u32,
            crate::pac::adccommon::vals::Presc::DIV4 => 4u32,
            crate::pac::adccommon::vals::Presc::DIV6 => 6u32,
            crate::pac::adccommon::vals::Presc::DIV8 => 8u32,
            crate::pac::adccommon::vals::Presc::DIV10 => 10u32,
            crate::pac::adccommon::vals::Presc::DIV12 => 12u32,
            crate::pac::adccommon::vals::Presc::DIV16 => 16u32,
            crate::pac::adccommon::vals::Presc::DIV32 => 32u32,
            crate::pac::adccommon::vals::Presc::DIV64 => 64u32,
            crate::pac::adccommon::vals::Presc::DIV128 => 128u32,
            crate::pac::adccommon::vals::Presc::DIV256 => 256u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
    fn denom(&self) -> u32 {
        match *self {
            crate::pac::adccommon::vals::Presc::DIV1 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV2 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV4 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV6 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV8 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV10 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV12 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV16 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV32 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV64 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV128 => 1u32,
            crate::pac::adccommon::vals::Presc::DIV256 => 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
#[allow(non_camel_case_types)]
pub mod peripheral_interrupts {
    pub mod ADC1 {
        pub type GLOBAL = crate::interrupt::typelevel::ADC1_2;
    }
    pub mod ADC12_COMMON {}
    pub mod ADC2 {
        pub type GLOBAL = crate::interrupt::typelevel::ADC1_2;
    }
    pub mod ADC3 {
        pub type GLOBAL = crate::interrupt::typelevel::ADC3;
    }
    pub mod ADC345_COMMON {}
    pub mod ADC4 {
        pub type GLOBAL = crate::interrupt::typelevel::ADC4;
    }
    pub mod ADC5 {
        pub type GLOBAL = crate::interrupt::typelevel::ADC5;
    }
    pub mod COMP1 {
        pub type WKUP = crate::interrupt::typelevel::COMP1_2_3;
    }
    pub mod COMP2 {
        pub type WKUP = crate::interrupt::typelevel::COMP1_2_3;
    }
    pub mod COMP3 {
        pub type WKUP = crate::interrupt::typelevel::COMP1_2_3;
    }
    pub mod COMP4 {
        pub type WKUP = crate::interrupt::typelevel::COMP4_5_6;
    }
    pub mod COMP5 {
        pub type WKUP = crate::interrupt::typelevel::COMP4_5_6;
    }
    pub mod COMP6 {
        pub type WKUP = crate::interrupt::typelevel::COMP4_5_6;
    }
    pub mod COMP7 {
        pub type WKUP = crate::interrupt::typelevel::COMP7;
    }
    pub mod CORDIC {
        pub type GLOBAL = crate::interrupt::typelevel::CORDIC;
    }
    pub mod CRC {}
    pub mod CRS {}
    pub mod DAC1 {
        pub type GLOBAL = crate::interrupt::typelevel::TIM6_DAC;
    }
    pub mod DAC2 {
        pub type GLOBAL = crate::interrupt::typelevel::TIM7_DAC;
    }
    pub mod DAC3 {
        pub type GLOBAL = crate::interrupt::typelevel::TIM6_DAC;
    }
    pub mod DAC4 {
        pub type GLOBAL = crate::interrupt::typelevel::TIM7_DAC;
    }
    pub mod DBGMCU {}
    pub mod DMA1 {
        pub type CH1 = crate::interrupt::typelevel::DMA1_CHANNEL1;
        pub type CH2 = crate::interrupt::typelevel::DMA1_CHANNEL2;
        pub type CH3 = crate::interrupt::typelevel::DMA1_CHANNEL3;
        pub type CH4 = crate::interrupt::typelevel::DMA1_CHANNEL4;
        pub type CH5 = crate::interrupt::typelevel::DMA1_CHANNEL5;
        pub type CH6 = crate::interrupt::typelevel::DMA1_CHANNEL6;
        pub type CH7 = crate::interrupt::typelevel::DMA1_CHANNEL7;
        pub type CH8 = crate::interrupt::typelevel::DMA1_CHANNEL8;
    }
    pub mod DMA2 {
        pub type CH1 = crate::interrupt::typelevel::DMA2_CHANNEL1;
        pub type CH2 = crate::interrupt::typelevel::DMA2_CHANNEL2;
        pub type CH3 = crate::interrupt::typelevel::DMA2_CHANNEL3;
        pub type CH4 = crate::interrupt::typelevel::DMA2_CHANNEL4;
        pub type CH5 = crate::interrupt::typelevel::DMA2_CHANNEL5;
        pub type CH6 = crate::interrupt::typelevel::DMA2_CHANNEL6;
        pub type CH7 = crate::interrupt::typelevel::DMA2_CHANNEL7;
        pub type CH8 = crate::interrupt::typelevel::DMA2_CHANNEL8;
    }
    pub mod DMAMUX1 {
        pub type OVR = crate::interrupt::typelevel::DMAMUX_OVR;
    }
    pub mod EXTI {
        pub type EXTI0 = crate::interrupt::typelevel::EXTI0;
        pub type EXTI1 = crate::interrupt::typelevel::EXTI1;
        pub type EXTI10 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI11 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI12 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI13 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI14 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI15 = crate::interrupt::typelevel::EXTI15_10;
        pub type EXTI2 = crate::interrupt::typelevel::EXTI2;
        pub type EXTI3 = crate::interrupt::typelevel::EXTI3;
        pub type EXTI4 = crate::interrupt::typelevel::EXTI4;
        pub type EXTI5 = crate::interrupt::typelevel::EXTI9_5;
        pub type EXTI6 = crate::interrupt::typelevel::EXTI9_5;
        pub type EXTI7 = crate::interrupt::typelevel::EXTI9_5;
        pub type EXTI8 = crate::interrupt::typelevel::EXTI9_5;
        pub type EXTI9 = crate::interrupt::typelevel::EXTI9_5;
    }
    pub mod FDCAN1 {
        pub type IT0 = crate::interrupt::typelevel::FDCAN1_IT0;
        pub type IT1 = crate::interrupt::typelevel::FDCAN1_IT1;
    }
    pub mod FDCAN2 {
        pub type IT0 = crate::interrupt::typelevel::FDCAN2_IT0;
        pub type IT1 = crate::interrupt::typelevel::FDCAN2_IT1;
    }
    pub mod FDCAN3 {
        pub type IT0 = crate::interrupt::typelevel::FDCAN3_IT0;
        pub type IT1 = crate::interrupt::typelevel::FDCAN3_IT1;
    }
    pub mod FDCANRAM1 {}
    pub mod FDCANRAM2 {}
    pub mod FDCANRAM3 {}
    pub mod FLASH {
        pub type GLOBAL = crate::interrupt::typelevel::FLASH;
    }
    pub mod FMAC {
        pub type GLOBAL = crate::interrupt::typelevel::FMAC;
    }
    pub mod GPIOA {}
    pub mod GPIOB {}
    pub mod GPIOC {}
    pub mod GPIOD {}
    pub mod GPIOE {}
    pub mod GPIOF {}
    pub mod GPIOG {}
    pub mod HRTIM1 {
        pub type FLT = crate::interrupt::typelevel::HRTIM1_FLT;
        pub type MASTER = crate::interrupt::typelevel::HRTIM1_MASTER;
        pub type TIMA = crate::interrupt::typelevel::HRTIM1_TIMA;
        pub type TIMB = crate::interrupt::typelevel::HRTIM1_TIMB;
        pub type TIMC = crate::interrupt::typelevel::HRTIM1_TIMC;
        pub type TIMD = crate::interrupt::typelevel::HRTIM1_TIMD;
        pub type TIME = crate::interrupt::typelevel::HRTIM1_TIME;
        pub type TIMF = crate::interrupt::typelevel::HRTIM1_TIMF;
    }
    pub mod I2C1 {
        pub type ER = crate::interrupt::typelevel::I2C1_ER;
        pub type EV = crate::interrupt::typelevel::I2C1_EV;
    }
    pub mod I2C2 {
        pub type ER = crate::interrupt::typelevel::I2C2_ER;
        pub type EV = crate::interrupt::typelevel::I2C2_EV;
    }
    pub mod I2C3 {
        pub type ER = crate::interrupt::typelevel::I2C3_ER;
        pub type EV = crate::interrupt::typelevel::I2C3_EV;
    }
    pub mod I2C4 {
        pub type ER = crate::interrupt::typelevel::I2C4_ER;
        pub type EV = crate::interrupt::typelevel::I2C4_EV;
    }
    pub mod IWDG {}
    pub mod LPTIM1 {
        pub type GLOBAL = crate::interrupt::typelevel::LPTIM1;
    }
    pub mod LPUART1 {
        pub type GLOBAL = crate::interrupt::typelevel::LPUART1;
    }
    pub mod OPAMP1 {}
    pub mod OPAMP2 {}
    pub mod OPAMP3 {}
    pub mod OPAMP4 {}
    pub mod OPAMP5 {}
    pub mod OPAMP6 {}
    pub mod PWR {}
    pub mod QUADSPI1 {
        pub type GLOBAL = crate::interrupt::typelevel::QUADSPI;
    }
    pub mod RCC {
        pub type CRS = crate::interrupt::typelevel::CRS;
        pub type GLOBAL = crate::interrupt::typelevel::RCC;
        pub type LSECSS = crate::interrupt::typelevel::RTC_TAMP_LSECSS;
    }
    pub mod RNG {
        pub type GLOBAL = crate::interrupt::typelevel::RNG;
    }
    pub mod RTC {
        pub type ALARM = crate::interrupt::typelevel::RTC_ALARM;
        pub type TAMP = crate::interrupt::typelevel::RTC_TAMP_LSECSS;
        pub type WKUP = crate::interrupt::typelevel::RTC_WKUP;
    }
    pub mod SAI1 {
        pub type A = crate::interrupt::typelevel::SAI1;
        pub type B = crate::interrupt::typelevel::SAI1;
    }
    pub mod SPI1 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI1;
    }
    pub mod SPI2 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI2;
    }
    pub mod SPI3 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI3;
    }
    pub mod SYSCFG {}
    pub mod TAMP {}
    pub mod TIM1 {
        pub type BRK = crate::interrupt::typelevel::TIM1_BRK_TIM15;
        pub type CC = crate::interrupt::typelevel::TIM1_CC;
        pub type COM = crate::interrupt::typelevel::TIM1_TRG_COM_TIM17;
        pub type TRG = crate::interrupt::typelevel::TIM1_TRG_COM_TIM17;
        pub type UP = crate::interrupt::typelevel::TIM1_UP_TIM16;
    }
    pub mod TIM15 {
        pub type BRK = crate::interrupt::typelevel::TIM1_BRK_TIM15;
        pub type CC = crate::interrupt::typelevel::TIM1_BRK_TIM15;
        pub type COM = crate::interrupt::typelevel::TIM1_BRK_TIM15;
        pub type TRG = crate::interrupt::typelevel::TIM1_BRK_TIM15;
        pub type UP = crate::interrupt::typelevel::TIM1_BRK_TIM15;
    }
    pub mod TIM16 {
        pub type BRK = crate::interrupt::typelevel::TIM1_UP_TIM16;
        pub type CC = crate::interrupt::typelevel::TIM1_UP_TIM16;
        pub type COM = crate::interrupt::typelevel::TIM1_UP_TIM16;
        pub type TRG = crate::interrupt::typelevel::TIM1_UP_TIM16;
        pub type UP = crate::interrupt::typelevel::TIM1_UP_TIM16;
    }
    pub mod TIM17 {
        pub type BRK = crate::interrupt::typelevel::TIM1_TRG_COM_TIM17;
        pub type CC = crate::interrupt::typelevel::TIM1_TRG_COM_TIM17;
        pub type COM = crate::interrupt::typelevel::TIM1_TRG_COM_TIM17;
        pub type TRG = crate::interrupt::typelevel::TIM1_TRG_COM_TIM17;
        pub type UP = crate::interrupt::typelevel::TIM1_TRG_COM_TIM17;
    }
    pub mod TIM2 {
        pub type BRK = crate::interrupt::typelevel::TIM2;
        pub type CC = crate::interrupt::typelevel::TIM2;
        pub type COM = crate::interrupt::typelevel::TIM2;
        pub type TRG = crate::interrupt::typelevel::TIM2;
        pub type UP = crate::interrupt::typelevel::TIM2;
    }
    pub mod TIM20 {
        pub type BRK = crate::interrupt::typelevel::TIM20_BRK;
        pub type CC = crate::interrupt::typelevel::TIM20_CC;
        pub type COM = crate::interrupt::typelevel::TIM20_TRG_COM;
        pub type TRG = crate::interrupt::typelevel::TIM20_TRG_COM;
        pub type UP = crate::interrupt::typelevel::TIM20_UP;
    }
    pub mod TIM3 {
        pub type BRK = crate::interrupt::typelevel::TIM3;
        pub type CC = crate::interrupt::typelevel::TIM3;
        pub type COM = crate::interrupt::typelevel::TIM3;
        pub type TRG = crate::interrupt::typelevel::TIM3;
        pub type UP = crate::interrupt::typelevel::TIM3;
    }
    pub mod TIM4 {
        pub type BRK = crate::interrupt::typelevel::TIM4;
        pub type CC = crate::interrupt::typelevel::TIM4;
        pub type COM = crate::interrupt::typelevel::TIM4;
        pub type TRG = crate::interrupt::typelevel::TIM4;
        pub type UP = crate::interrupt::typelevel::TIM4;
    }
    pub mod TIM5 {
        pub type BRK = crate::interrupt::typelevel::TIM5;
        pub type CC = crate::interrupt::typelevel::TIM5;
        pub type COM = crate::interrupt::typelevel::TIM5;
        pub type TRG = crate::interrupt::typelevel::TIM5;
        pub type UP = crate::interrupt::typelevel::TIM5;
    }
    pub mod TIM6 {
        pub type BRK = crate::interrupt::typelevel::TIM6_DAC;
        pub type CC = crate::interrupt::typelevel::TIM6_DAC;
        pub type COM = crate::interrupt::typelevel::TIM6_DAC;
        pub type TRG = crate::interrupt::typelevel::TIM6_DAC;
        pub type UP = crate::interrupt::typelevel::TIM6_DAC;
    }
    pub mod TIM7 {
        pub type BRK = crate::interrupt::typelevel::TIM7_DAC;
        pub type CC = crate::interrupt::typelevel::TIM7_DAC;
        pub type COM = crate::interrupt::typelevel::TIM7_DAC;
        pub type TRG = crate::interrupt::typelevel::TIM7_DAC;
        pub type UP = crate::interrupt::typelevel::TIM7_DAC;
    }
    pub mod TIM8 {
        pub type BRK = crate::interrupt::typelevel::TIM8_BRK;
        pub type CC = crate::interrupt::typelevel::TIM8_CC;
        pub type COM = crate::interrupt::typelevel::TIM8_TRG_COM;
        pub type TRG = crate::interrupt::typelevel::TIM8_TRG_COM;
        pub type UP = crate::interrupt::typelevel::TIM8_UP;
    }
    pub mod UART4 {
        pub type GLOBAL = crate::interrupt::typelevel::UART4;
    }
    pub mod UART5 {
        pub type GLOBAL = crate::interrupt::typelevel::UART5;
    }
    pub mod UCPD1 {
        pub type GLOBAL = crate::interrupt::typelevel::UCPD1;
    }
    pub mod UID {}
    pub mod USART1 {
        pub type GLOBAL = crate::interrupt::typelevel::USART1;
    }
    pub mod USART2 {
        pub type GLOBAL = crate::interrupt::typelevel::USART2;
    }
    pub mod USART3 {
        pub type GLOBAL = crate::interrupt::typelevel::USART3;
    }
    pub mod USB {
        pub type HP = crate::interrupt::typelevel::USB_HP;
        pub type LP = crate::interrupt::typelevel::USB_LP;
        pub type WKUP = crate::interrupt::typelevel::USBWAKEUP;
    }
    pub mod USBRAM {}
    pub mod VREFBUF {}
    pub mod VREFINTCAL {}
    pub mod WWDG {
        pub type GLOBAL = crate::interrupt::typelevel::WWDG;
        pub type RST = crate::interrupt::typelevel::WWDG;
    }
}
dma_channel_impl!(DMA1_CH1, 0u8, crate::interrupt::typelevel::DMA1_CHANNEL1);
dma_channel_impl!(DMA1_CH2, 1u8, crate::interrupt::typelevel::DMA1_CHANNEL2);
dma_channel_impl!(DMA1_CH3, 2u8, crate::interrupt::typelevel::DMA1_CHANNEL3);
dma_channel_impl!(DMA1_CH4, 3u8, crate::interrupt::typelevel::DMA1_CHANNEL4);
dma_channel_impl!(DMA1_CH5, 4u8, crate::interrupt::typelevel::DMA1_CHANNEL5);
dma_channel_impl!(DMA1_CH6, 5u8, crate::interrupt::typelevel::DMA1_CHANNEL6);
dma_channel_impl!(DMA1_CH7, 6u8, crate::interrupt::typelevel::DMA1_CHANNEL7);
dma_channel_impl!(DMA1_CH8, 7u8, crate::interrupt::typelevel::DMA1_CHANNEL8);
dma_channel_impl!(DMA2_CH1, 8u8, crate::interrupt::typelevel::DMA2_CHANNEL1);
dma_channel_impl!(DMA2_CH2, 9u8, crate::interrupt::typelevel::DMA2_CHANNEL2);
dma_channel_impl!(DMA2_CH3, 10u8, crate::interrupt::typelevel::DMA2_CHANNEL3);
dma_channel_impl!(DMA2_CH4, 11u8, crate::interrupt::typelevel::DMA2_CHANNEL4);
dma_channel_impl!(DMA2_CH5, 12u8, crate::interrupt::typelevel::DMA2_CHANNEL5);
dma_channel_impl!(DMA2_CH6, 13u8, crate::interrupt::typelevel::DMA2_CHANNEL6);
dma_channel_impl!(DMA2_CH7, 14u8, crate::interrupt::typelevel::DMA2_CHANNEL7);
dma_channel_impl!(DMA2_CH8, 15u8, crate::interrupt::typelevel::DMA2_CHANNEL8);
pub(crate) const DMA_CHANNELS: &[crate::dma::ChannelInfo] = &[
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA1),
        num: 0usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 0usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA1),
        num: 1usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 1usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA1),
        num: 2usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 2usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA1),
        num: 3usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 3usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA1),
        num: 4usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 4usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA1),
        num: 5usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 5usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA1),
        num: 6usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 6usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA1),
        num: 7usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 7usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA2),
        num: 0usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 8usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA2),
        num: 1usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 9usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA2),
        num: 2usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 10usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA2),
        num: 3usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 11usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA2),
        num: 4usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 12usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA2),
        num: 5usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 13usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA2),
        num: 6usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 14usize,
        }),
    },
    crate::dma::ChannelInfo {
        dma: crate::dma::DmaInfo::Bdma(crate::pac::DMA2),
        num: 7usize,
        #[cfg(feature = "low-power")]
        stop_mode: crate::rcc::StopMode::Stop1,
        dmamux: Some(crate::dma::DmamuxInfo {
            mux: crate::pac::DMAMUX1,
            num: 15usize,
        }),
    },
];
pub const fn gpio_block(port_num: usize) -> crate::pac::gpio::Gpio {
    #[cfg(stm32n6)]
    let port_num = if port_num > 7 { port_num + 5 } else { port_num };
    unsafe { crate::pac::gpio::Gpio::from_ptr((1207959552usize + 1024usize * port_num) as _) }
}
pub const FLASH_BASE: usize = 134217728usize;
pub const FLASH_SIZE: usize = 524288usize;
pub const WRITE_SIZE: usize = 8usize;
