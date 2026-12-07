#[doc = "Register `LP_AONCLKRST_RESET_CAUSE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_RESET_CAUSE` writer"]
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
    #[doc = "Bits 0:5 - 6'h1: POR reset 6'h9: PMU LP PERI power down reset 6'ha: PMU LP CPU reset 6'hf: brown out reset 6'h10: LP watchdog chip reset 6'h12: super watch dog reset 6'h13: glitch reset 6'h14: software reset"]
    #[inline(always)]
    pub fn lp_aonclkrst_lpcore_reset_cause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_lpcore_reset_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:12 - 6'h1: POR reset 6'h3: digital system software reset 6'h5: PMU HP system power down reset 6'h7: HP system reset from HP watchdog 6'h9: HP system reset from LP watchdog 6'hb: HP core reset from HP watchdog 6'hc: HP core software reset 6'hd: HP core reset from LP watchdog 6'hf: brown out reset 6'h10: LP watchdog chip reset 6'h12: super watch dog reset 6'h13: glitch reset 6'h14: efuse crc error reset 6'h16: HP usb jtag chip reset 6'h17: HP usb uart chip reset 6'h18: HP jtag reset 6'h1a: HP core lockup"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_reset_cause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x3f) as u8)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_reset_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:19 - 6'h1: POR reset 6'h3: digital system software reset 6'h5: PMU HP system power down reset 6'h7: HP system reset from HP watchdog 6'h9: HP system reset from LP watchdog 6'hb: HP core reset from HP watchdog 6'hc: HP core software reset 6'hd: HP core reset from LP watchdog 6'hf: brown out reset 6'h10: LP watchdog chip reset 6'h12: super watch dog reset 6'h13: glitch reset 6'h14: efuse crc error reset 6'h16: HP usb jtag chip reset 6'h17: HP usb uart chip reset 6'h18: HP jtag reset 6'h1a: HP core lockup"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_reset_cause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x3f) as u8)
    }
    #[doc = "Bit 20 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_reset_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 25 - 1'b0: enable lpcore pmu_lp_cpu_reset reset_cause, 1'b1: disable lpcore pmu_lp_cpu_reset reset_cause"]
    #[inline(always)]
    pub fn lp_aonclkrst_lpcore_reset_cause_pmu_lp_cpu_mask(&self) -> crate::BitReader {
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
    #[doc = "Bit 25 - 1'b0: enable lpcore pmu_lp_cpu_reset reset_cause, 1'b1: disable lpcore pmu_lp_cpu_reset reset_cause"]
    #[inline(always)]
    pub fn lp_aonclkrst_lpcore_reset_cause_pmu_lp_cpu_mask(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_lpcore_reset_cause_clr(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_lpcore_reset_flag_clr(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_reset_cause_clr(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_reset_flag_clr(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_reset_cause_clr(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_reset_flag_clr(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_RESET_CAUSE_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_AONCLKRST_RESET_CAUSE` register"]
pub struct LP_AONCLKRST_RESET_CAUSE_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_RESET_CAUSE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200_0000;
}
