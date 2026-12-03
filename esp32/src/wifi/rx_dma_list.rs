#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "RX_DMA_LIST"]
pub struct RX_DMA_LIST {
    ptr: *mut u8,
}
unsafe impl Send for RX_DMA_LIST {}
unsafe impl crate::FromPtr for RX_DMA_LIST {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl RX_DMA_LIST {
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
    #[doc = "0x00 - base address of the RX DMA list"]
    #[inline(always)]
    pub const fn rx_descr_base(self) -> RX_DESCR_BASE {
        unsafe { <RX_DESCR_BASE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - next item in the RX DMA list"]
    #[inline(always)]
    pub const fn rx_descr_next(self) -> RX_DESCR_NEXT {
        unsafe { <RX_DESCR_NEXT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - last item in RX DMA list"]
    #[inline(always)]
    pub const fn rx_descr_last(self) -> RX_DESCR_LAST {
        unsafe { <RX_DESCR_LAST>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
}
#[doc = "base address of the RX DMA list\n\nRead-write, reset value `0`. Fields: [`R`](rx_descr_base::R), [`W`](rx_descr_base::W)."]
pub type RX_DESCR_BASE = crate::Reg<rx_descr_base::RX_DESCR_BASE_SPEC>;
#[doc = "base address of the RX DMA list"]
pub mod rx_descr_base;
#[doc = "next item in the RX DMA list\n\nRead-write, reset value `0`. Fields: [`R`](rx_descr_next::R), [`W`](rx_descr_next::W)."]
pub type RX_DESCR_NEXT = crate::Reg<rx_descr_next::RX_DESCR_NEXT_SPEC>;
#[doc = "next item in the RX DMA list"]
pub mod rx_descr_next;
#[doc = "last item in RX DMA list\n\nRead-write, reset value `0`. Fields: [`R`](rx_descr_last::R), [`W`](rx_descr_last::W)."]
pub type RX_DESCR_LAST = crate::Reg<rx_descr_last::RX_DESCR_LAST_SPEC>;
#[doc = "last item in RX DMA list"]
pub mod rx_descr_last;
