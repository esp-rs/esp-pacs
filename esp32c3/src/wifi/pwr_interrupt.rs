#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Status and clear for the WIFI_PWR interrupt"]
pub struct PWR_INTERRUPT {
    ptr: *mut u8,
}
unsafe impl Send for PWR_INTERRUPT {}
unsafe impl crate::FromPtr for PWR_INTERRUPT {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl PWR_INTERRUPT {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - Interrupt status for the WIFI_PWR interrupt"]
    #[inline(always)]
    pub const fn pwr_int_status(self) -> PWR_INT_STATUS {
        unsafe { <PWR_INT_STATUS>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Interrupt status clear for the WIFI_PWR interrupt"]
    #[inline(always)]
    pub const fn pwr_int_clear(self) -> PWR_INT_CLEAR {
        unsafe { <PWR_INT_CLEAR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "Interrupt status for the WIFI_PWR interrupt\n\nRead-write, reset value `0`. Fields: [`R`](pwr_int_status::R), [`W`](pwr_int_status::W)."]
pub type PWR_INT_STATUS = crate::Reg<pwr_int_status::PWR_INT_STATUS_SPEC>;
#[doc = "Interrupt status for the WIFI_PWR interrupt"]
pub mod pwr_int_status;
#[doc = "Interrupt status clear for the WIFI_PWR interrupt\n\nRead-write, reset value `0`. Fields: [`R`](pwr_int_clear::R), [`W`](pwr_int_clear::W)."]
pub type PWR_INT_CLEAR = crate::Reg<pwr_int_clear::PWR_INT_CLEAR_SPEC>;
#[doc = "Interrupt status clear for the WIFI_PWR interrupt"]
pub mod pwr_int_clear;
