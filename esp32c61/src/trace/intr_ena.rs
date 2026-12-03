#[doc = "Register `INTR_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTR_ENA` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Write 1 to enable TRACE_FIFO_OVERFLOW_INTR"]
    #[inline(always)]
    pub fn fifo_overflow_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 to enable TRACE_MEM_FULL_INTR"]
    #[inline(always)]
    pub fn mem_full_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 to enable TRACE_FIFO_OVERFLOW_INTR"]
    #[inline(always)]
    pub fn fifo_overflow_intr_ena(&mut self) -> crate::BitWriter<'_, INTR_ENA_SPEC> {
        <crate::BitWriter<'_, INTR_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to enable TRACE_MEM_FULL_INTR"]
    #[inline(always)]
    pub fn mem_full_intr_ena(&mut self) -> crate::BitWriter<'_, INTR_ENA_SPEC> {
        <crate::BitWriter<'_, INTR_ENA_SPEC>>::new(self, 1)
    }
}
#[doc = "`INTR_ENA` register"]
pub struct INTR_ENA_SPEC;
unsafe impl crate::RegisterSpec for INTR_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
