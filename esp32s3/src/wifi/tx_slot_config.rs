#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Configuration and DMA descriptor of a TX slot"]
pub struct TX_SLOT_CONFIG {
    ptr: *mut u8,
}
unsafe impl Send for TX_SLOT_CONFIG {}
unsafe impl crate::FromPtr for TX_SLOT_CONFIG {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl TX_SLOT_CONFIG {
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
    #[doc = "0x00 - Channel access parameters of a slot"]
    #[inline(always)]
    pub const fn config(self) -> CONFIG {
        unsafe { <CONFIG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - DMA descriptor address and slot state"]
    #[inline(always)]
    pub const fn plcp0(self) -> PLCP0 {
        unsafe { <PLCP0>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "Channel access parameters of a slot\n\nRead-write, reset value `0`. Fields: [`R`](config::R), [`W`](config::W)."]
pub type CONFIG = crate::Reg<config::CONFIG_SPEC>;
#[doc = "Channel access parameters of a slot"]
pub mod config;
#[doc = "DMA descriptor address and slot state\n\nRead-write, reset value `0`. Fields: [`R`](plcp0::R), [`W`](plcp0::W)."]
pub type PLCP0 = crate::Reg<plcp0::PLCP0_SPEC>;
#[doc = "DMA descriptor address and slot state"]
pub mod plcp0;
