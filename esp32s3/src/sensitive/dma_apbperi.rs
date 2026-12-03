#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster DMA_APBPERI%s, containing DMA_APBPERI*_PMS_CONSTRAIN_0, DMA_APBPERI*_PMS_CONSTRAIN_1"]
pub struct DMA_APBPERI {
    ptr: *mut u8,
}
unsafe impl Send for DMA_APBPERI {}
unsafe impl crate::FromPtr for DMA_APBPERI {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl DMA_APBPERI {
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
    #[doc = "0x00 - spi2 dma permission configuration register 0."]
    #[inline(always)]
    pub const fn pms_constrain_0(self) -> PMS_CONSTRAIN_0 {
        unsafe { <PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - spi2 dma permission configuration register 1."]
    #[inline(always)]
    pub const fn pms_constrain_1(self) -> PMS_CONSTRAIN_1 {
        unsafe { <PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "spi2 dma permission configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](pms_constrain_0::R), [`W`](pms_constrain_0::W)."]
pub type PMS_CONSTRAIN_0 = crate::Reg<pms_constrain_0::PMS_CONSTRAIN_0_SPEC>;
#[doc = "spi2 dma permission configuration register 0."]
pub mod pms_constrain_0;
#[doc = "spi2 dma permission configuration register 1.\n\nRead-write, reset value `0x0fff`. Fields: [`R`](pms_constrain_1::R), [`W`](pms_constrain_1::W)."]
pub type PMS_CONSTRAIN_1 = crate::Reg<pms_constrain_1::PMS_CONSTRAIN_1_SPEC>;
#[doc = "spi2 dma permission configuration register 1."]
pub mod pms_constrain_1;
