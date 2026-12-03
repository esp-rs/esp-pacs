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
    #[doc = "0x00 - SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_0_REG"]
    #[inline(always)]
    pub const fn pms_constrain_0(self) -> PMS_CONSTRAIN_0 {
        unsafe { <PMS_CONSTRAIN_0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_1_REG"]
    #[inline(always)]
    pub const fn pms_constrain_1(self) -> PMS_CONSTRAIN_1 {
        unsafe { <PMS_CONSTRAIN_1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](pms_constrain_0::R), [`W`](pms_constrain_0::W)."]
pub type PMS_CONSTRAIN_0 = crate::Reg<pms_constrain_0::PMS_CONSTRAIN_0_SPEC>;
#[doc = "SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_0_REG"]
pub mod pms_constrain_0;
#[doc = "SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_1_REG\n\nRead-write, reset value `0x000f_f0ff`. Fields: [`R`](pms_constrain_1::R), [`W`](pms_constrain_1::W)."]
pub type PMS_CONSTRAIN_1 = crate::Reg<pms_constrain_1::PMS_CONSTRAIN_1_SPEC>;
#[doc = "SENSITIVE_DMA_APBPERI_SPI2_PMS_CONSTRAIN_1_REG"]
pub mod pms_constrain_1;
