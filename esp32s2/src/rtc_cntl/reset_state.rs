#[doc = "Register `RESET_STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RESET_STATE` writer"]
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
    #[doc = "Bits 0:5 - Stores the CPU reset cause."]
    #[inline(always)]
    pub fn reset_cause_procpu(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - reset cause of APP CPU"]
    #[inline(always)]
    pub fn reset_cause_appcpu(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bit 12 - APP CPU state vector sel"]
    #[inline(always)]
    pub fn appcpu_stat_vector_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Selects the CPU state vector."]
    #[inline(always)]
    pub fn procpu_stat_vector_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 12 - APP CPU state vector sel"]
    #[inline(always)]
    pub fn appcpu_stat_vector_sel(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Selects the CPU state vector."]
    #[inline(always)]
    pub fn procpu_stat_vector_sel(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 13)
    }
}
#[doc = "`RESET_STATE` register"]
pub struct RESET_STATE_SPEC;
unsafe impl crate::RegisterSpec for RESET_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3000;
}
