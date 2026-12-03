#[doc = "Register `LPCORE_RESET_CAUSE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPCORE_RESET_CAUSE` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn lpcore_reset_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:6 - 6'h1: POR reset 6'h9: PMU LP PERI power down reset 6'ha: PMU LP CPU reset 6'hf: brown out reset 6'h10: LP watchdog chip reset 6'h12: super watch dog reset 6'h13: glitch reset 6'h14: software reset"]
    #[inline(always)]
    pub fn lpcore_reset_cause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x3f) as u8)
    }
    #[doc = "Bit 29 - 1'b0: enable lpcore pmu_lp_cpu_reset reset_cause, 1'b1: disable lpcore pmu_lp_cpu_reset reset_cause"]
    #[inline(always)]
    pub fn pmu_lp_cpu_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 29 - 1'b0: enable lpcore pmu_lp_cpu_reset reset_cause, 1'b1: disable lpcore pmu_lp_cpu_reset reset_cause"]
    #[inline(always)]
    pub fn pmu_lp_cpu_mask(&mut self) -> crate::BitWriter<'_, LPCORE_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, LPCORE_RESET_CAUSE_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn clr(&mut self) -> crate::BitWriter<'_, LPCORE_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, LPCORE_RESET_CAUSE_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lpcore_reset_flag_clr(&mut self) -> crate::BitWriter<'_, LPCORE_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, LPCORE_RESET_CAUSE_SPEC>>::new(self, 31)
    }
}
#[doc = "`LPCORE_RESET_CAUSE` register"]
pub struct LPCORE_RESET_CAUSE_SPEC;
unsafe impl crate::RegisterSpec for LPCORE_RESET_CAUSE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2000_0000;
}
