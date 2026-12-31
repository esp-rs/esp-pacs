#[doc = r"Enumeration of all the interrupts."]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Interrupt {
    #[doc = "0 - TOUCH_DONE_INT"]
    TOUCH_DONE_INT               = 0,
    #[doc = "1 - TOUCH_INACTIVE_INT"]
    TOUCH_INACTIVE_INT           = 1,
    #[doc = "2 - TOUCH_ACTIVE_INT"]
    TOUCH_ACTIVE_INT             = 2,
    #[doc = "3 - SARADC1_DONE_INT"]
    SARADC1_DONE_INT             = 3,
    #[doc = "4 - SARADC2_DONE_INT"]
    SARADC2_DONE_INT             = 4,
    #[doc = "5 - TSENS_DONE_INT"]
    TSENS_DONE_INT               = 5,
    #[doc = "6 - RISCV_START_INT"]
    RISCV_START_INT              = 6,
    #[doc = "7 - SW_INT"]
    SW_INT                       = 7,
    #[doc = "8 - SWD_INT"]
    SWD_INT                      = 8,
    #[doc = "9 - TOUCH_TIME_OUT_INT"]
    TOUCH_TIME_OUT_INT           = 9,
    #[doc = "10 - TOUCH_APPROACH_LOOP_DONE_INT"]
    TOUCH_APPROACH_LOOP_DONE_INT = 10,
    #[doc = "11 - TOUCH_SCAN_DONE_INT"]
    TOUCH_SCAN_DONE_INT          = 11,
}
#[doc = r" TryFromInterruptError"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Debug, Copy, Clone)]
pub struct TryFromInterruptError(());
impl Interrupt {
    #[doc = r" Bitmask of the interrupt numbers that name a variant."]
    #[doc = r""]
    #[doc = r" Bit `n % 32` of word `n / 32` is set if interrupt number `n` is a variant of [`Interrupt`]."]
    pub const MASK: [u32; 1] = [0x0fff];
    #[doc = r" Attempt to convert a given value into an `Interrupt`"]
    #[inline]
    pub fn try_from(value: u8) -> Result<Self, TryFromInterruptError> {
        match value {
            0 => Ok(Interrupt::TOUCH_DONE_INT),
            1 => Ok(Interrupt::TOUCH_INACTIVE_INT),
            2 => Ok(Interrupt::TOUCH_ACTIVE_INT),
            3 => Ok(Interrupt::SARADC1_DONE_INT),
            4 => Ok(Interrupt::SARADC2_DONE_INT),
            5 => Ok(Interrupt::TSENS_DONE_INT),
            6 => Ok(Interrupt::RISCV_START_INT),
            7 => Ok(Interrupt::SW_INT),
            8 => Ok(Interrupt::SWD_INT),
            9 => Ok(Interrupt::TOUCH_TIME_OUT_INT),
            10 => Ok(Interrupt::TOUCH_APPROACH_LOOP_DONE_INT),
            11 => Ok(Interrupt::TOUCH_SCAN_DONE_INT),
            _ => Err(TryFromInterruptError(())),
        }
    }
}
