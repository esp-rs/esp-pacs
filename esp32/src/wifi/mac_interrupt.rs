#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Status and clear for the Wi-Fi MAC interrupt"]
pub struct MAC_INTERRUPT {
    ptr: *mut u8,
}
unsafe impl Send for MAC_INTERRUPT {}
unsafe impl crate::FromPtr for MAC_INTERRUPT {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl MAC_INTERRUPT {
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
    #[doc = "0x00 - Interrupt status of WIFI peripheral"]
    #[inline(always)]
    pub const fn wifi_int_status(self) -> WIFI_INT_STATUS {
        unsafe { <WIFI_INT_STATUS>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Interrupt status clear of WIFI peripheral"]
    #[inline(always)]
    pub const fn wifi_int_clear(self) -> WIFI_INT_CLEAR {
        unsafe { <WIFI_INT_CLEAR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "Interrupt status of WIFI peripheral\n\nRead-write, reset value `0`. Fields: [`R`](wifi_int_status::R), [`W`](wifi_int_status::W)."]
pub type WIFI_INT_STATUS = crate::Reg<wifi_int_status::WIFI_INT_STATUS_SPEC>;
#[doc = "Interrupt status of WIFI peripheral"]
pub mod wifi_int_status;
#[doc = "Interrupt status clear of WIFI peripheral\n\nRead-write, reset value `0`. Fields: [`R`](wifi_int_clear::R), [`W`](wifi_int_clear::W)."]
pub type WIFI_INT_CLEAR = crate::Reg<wifi_int_clear::WIFI_INT_CLEAR_SPEC>;
#[doc = "Interrupt status clear of WIFI peripheral"]
pub mod wifi_int_clear;
