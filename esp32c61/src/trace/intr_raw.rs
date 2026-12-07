#[doc = "Register `INTR_RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - The raw interrupt status of TRACE_FIFO_OVERFLOW_INTR."]
    #[inline(always)]
    pub fn fifo_overflow_intr_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The raw interrupt status of TRACE_MEM_FULL_INTR"]
    #[inline(always)]
    pub fn mem_full_intr_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`INTR_RAW` register"]
pub struct INTR_RAW_SPEC;
unsafe impl crate::RegisterSpec for INTR_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
