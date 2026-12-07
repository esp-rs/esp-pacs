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
    #[doc = "Bits 0:5 - reset cause of PRO CPU"]
    #[inline(always)]
    pub fn reset_cause_procpu(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 13 - PRO CPU state vector sel"]
    #[inline(always)]
    pub fn stat_vector_sel_procpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 19 - PROCPU OcdHaltOnReset"]
    #[inline(always)]
    pub fn ocd_halt_on_reset_procpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Need add desc"]
    #[inline(always)]
    pub fn dreset_mask_procpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - reset cause of PRO CPU"]
    #[inline(always)]
    pub fn reset_cause_procpu(&mut self) -> crate::FieldWriter<'_, RESET_STATE_SPEC, 6> {
        <crate::FieldWriter<'_, RESET_STATE_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bit 13 - PRO CPU state vector sel"]
    #[inline(always)]
    pub fn stat_vector_sel_procpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 19 - PROCPU OcdHaltOnReset"]
    #[inline(always)]
    pub fn ocd_halt_on_reset_procpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Need add desc"]
    #[inline(always)]
    pub fn dreset_mask_procpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 20)
    }
}
#[doc = "`RESET_STATE` register"]
pub struct RESET_STATE_SPEC;
unsafe impl crate::RegisterSpec for RESET_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2000;
}
