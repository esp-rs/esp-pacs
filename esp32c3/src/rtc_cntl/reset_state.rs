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
    #[doc = "Bits 6:11 - reset cause of APP CPU"]
    #[inline(always)]
    pub fn reset_cause_appcpu(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bit 12 - APP CPU state vector sel"]
    #[inline(always)]
    pub fn stat_vector_sel_appcpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - PRO CPU state vector sel"]
    #[inline(always)]
    pub fn stat_vector_sel_procpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - PRO CPU reset_flag"]
    #[inline(always)]
    pub fn all_reset_flag_procpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - APP CPU reset flag"]
    #[inline(always)]
    pub fn all_reset_flag_appcpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 18 - APPCPU OcdHaltOnReset"]
    #[inline(always)]
    pub fn ocd_halt_on_reset_appcpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - PROCPU OcdHaltOnReset"]
    #[inline(always)]
    pub fn ocd_halt_on_reset_procpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - configure jtag reset configure"]
    #[inline(always)]
    pub fn jtag_reset_flag_procpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - configure jtag reset configure"]
    #[inline(always)]
    pub fn jtag_reset_flag_appcpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 24 - configure dreset configure"]
    #[inline(always)]
    pub fn dreset_mask_appcpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - configure dreset configure"]
    #[inline(always)]
    pub fn dreset_mask_procpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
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
    pub fn stat_vector_sel_appcpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - PRO CPU state vector sel"]
    #[inline(always)]
    pub fn stat_vector_sel_procpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 16 - clear PRO CPU reset_flag"]
    #[inline(always)]
    pub fn all_reset_flag_clr_procpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - clear APP CPU reset flag"]
    #[inline(always)]
    pub fn all_reset_flag_clr_appcpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - APPCPU OcdHaltOnReset"]
    #[inline(always)]
    pub fn ocd_halt_on_reset_appcpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - PROCPU OcdHaltOnReset"]
    #[inline(always)]
    pub fn ocd_halt_on_reset_procpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 22 - configure jtag reset configure"]
    #[inline(always)]
    pub fn jtag_reset_flag_clr_procpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - configure jtag reset configure"]
    #[inline(always)]
    pub fn jtag_reset_flag_clr_appcpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - configure dreset configure"]
    #[inline(always)]
    pub fn dreset_mask_appcpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - configure dreset configure"]
    #[inline(always)]
    pub fn dreset_mask_procpu(&mut self) -> crate::BitWriter<'_, RESET_STATE_SPEC> {
        <crate::BitWriter<'_, RESET_STATE_SPEC>>::new(self, 25)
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
