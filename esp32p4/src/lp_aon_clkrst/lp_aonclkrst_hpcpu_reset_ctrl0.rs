#[doc = "Register `LP_AONCLKRST_HPCPU_RESET_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_HPCPU_RESET_CTRL0` writer"]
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
    #[doc = "Bit 0 - write 1 to enable hpcore0 lockup reset feature, write 0 to disable hpcore0 lockup reset feature"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_lockup_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_lp_wdt_hpcore0_reset_length(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bit 4 - write 1 to enable lp_wdt reset hpcore0 feature, write 0 to disable lp_wdt reset hpcore0 feature"]
    #[inline(always)]
    pub fn lp_aonclkrst_lp_wdt_hpcore0_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:11 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_stall_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x7f) as u8)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_stall_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_ocd_halt_on_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - 1'b1: boot from HP TCM ROM: 0x4FC00000 1'b0: boot from LP TCM RAM: 0x50108000"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_stat_vector_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - write 1 to enable hpcore1 lockup reset feature, write 0 to disable hpcore1 lockup reset feature"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_lockup_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:19 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_lp_wdt_hpcore1_reset_length(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bit 20 - write 1 to enable lp_wdt reset hpcore1 feature, write 0 to disable lp_wdt reset hpcore1 feature"]
    #[inline(always)]
    pub fn lp_aonclkrst_lp_wdt_hpcore1_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:27 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_stall_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0x7f) as u8)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_stall_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_ocd_halt_on_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 1'b1: boot from HP TCM ROM: 0x4FC00000 1'b0: boot from LP TCM RAM: 0x50108000"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_stat_vector_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - write 1 to enable hpcore0 lockup reset feature, write 0 to disable hpcore0 lockup reset feature"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_lockup_reset_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:3 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_lp_wdt_hpcore0_reset_length(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC, 3> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC, 3>>::new(self, 1)
    }
    #[doc = "Bit 4 - write 1 to enable lp_wdt reset hpcore0 feature, write 0 to disable lp_wdt reset hpcore0 feature"]
    #[inline(always)]
    pub fn lp_aonclkrst_lp_wdt_hpcore0_reset_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:11 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_stall_wait(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC, 7> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC, 7>>::new(self, 5)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_stall_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_sw_reset(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_ocd_halt_on_reset(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - 1'b1: boot from HP TCM ROM: 0x4FC00000 1'b0: boot from LP TCM RAM: 0x50108000"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_stat_vector_sel(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - write 1 to enable hpcore1 lockup reset feature, write 0 to disable hpcore1 lockup reset feature"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_lockup_reset_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:19 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_lp_wdt_hpcore1_reset_length(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC, 3> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC, 3>>::new(self, 17)
    }
    #[doc = "Bit 20 - write 1 to enable lp_wdt reset hpcore1 feature, write 0 to disable lp_wdt reset hpcore1 feature"]
    #[inline(always)]
    pub fn lp_aonclkrst_lp_wdt_hpcore1_reset_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 20)
    }
    #[doc = "Bits 21:27 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_stall_wait(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC, 7> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC, 7>>::new(self, 21)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_stall_en(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_sw_reset(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_ocd_halt_on_reset(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 1'b1: boot from HP TCM ROM: 0x4FC00000 1'b0: boot from LP TCM RAM: 0x50108000"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_stat_vector_sel(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_AONCLKRST_HPCPU_RESET_CTRL0` register"]
pub struct LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_HPCPU_RESET_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8002_8002;
}
