#[doc = r"Enumeration of all the interrupts."]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Interrupt {
    #[doc = "0 - LP_IO_INT"]
    LP_IO_INT    = 0,
    #[doc = "1 - LP_I2C_INT"]
    LP_I2C_INT   = 1,
    #[doc = "2 - LP_UART_INT"]
    LP_UART_INT  = 2,
    #[doc = "3 - LP_TIMER_INT"]
    LP_TIMER_INT = 3,
    #[doc = "5 - PMU_LP_INT"]
    PMU_LP_INT   = 5,
}
#[doc = r" TryFromInterruptError"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Debug, Copy, Clone)]
pub struct TryFromInterruptError(());
impl Interrupt {
    #[doc = r" Bitmask of the interrupt numbers that name a variant."]
    #[doc = r""]
    #[doc = r" Bit `n % 32` of word `n / 32` is set if interrupt number `n` is a variant of [`Interrupt`]."]
    pub const MASK: [u32; 1] = [0x2f];
    #[doc = r" Attempt to convert a given value into an `Interrupt`"]
    #[inline]
    pub fn try_from(value: u8) -> Result<Self, TryFromInterruptError> {
        match value {
            0 => Ok(Interrupt::LP_IO_INT),
            1 => Ok(Interrupt::LP_I2C_INT),
            2 => Ok(Interrupt::LP_UART_INT),
            3 => Ok(Interrupt::LP_TIMER_INT),
            5 => Ok(Interrupt::PMU_LP_INT),
            _ => Err(TryFromInterruptError(())),
        }
    }
}
