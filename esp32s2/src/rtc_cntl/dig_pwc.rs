#[doc = "Register `DIG_PWC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DIG_PWC` writer"]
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
    #[doc = "Bit 3 - Set this bit to FPD the memories in the digital system in sleep."]
    #[inline(always)]
    pub fn lslp_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to FPU the memories in the digital system."]
    #[inline(always)]
    pub fn lslp_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - ROM force power down"]
    #[inline(always)]
    pub fn rom0_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - ROM force power up"]
    #[inline(always)]
    pub fn rom0_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - internal SRAM 0 force power down"]
    #[inline(always)]
    pub fn inter_ram0_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - internal SRAM 0 force power up"]
    #[inline(always)]
    pub fn inter_ram0_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - internal SRAM 1 force power down"]
    #[inline(always)]
    pub fn inter_ram1_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - internal SRAM 1 force power up"]
    #[inline(always)]
    pub fn inter_ram1_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - internal SRAM 2 force power down"]
    #[inline(always)]
    pub fn inter_ram2_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - internal SRAM 2 force power up"]
    #[inline(always)]
    pub fn inter_ram2_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - internal SRAM 3 force power down"]
    #[inline(always)]
    pub fn inter_ram3_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - internal SRAM 3 force power up"]
    #[inline(always)]
    pub fn inter_ram3_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - internal SRAM 4 force power down"]
    #[inline(always)]
    pub fn inter_ram4_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - internal SRAM 4 force power up"]
    #[inline(always)]
    pub fn inter_ram4_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Set this bit to FPD the Wi-Fi circuit."]
    #[inline(always)]
    pub fn wifi_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Set this bit to FPU the Wi-Fi circuit."]
    #[inline(always)]
    pub fn wifi_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Set this bit to FPD the digital system."]
    #[inline(always)]
    pub fn dg_wrap_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Set this bit to FPD the DC-DC convertor in the digital system."]
    #[inline(always)]
    pub fn dg_wrap_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Set this bit to FPD the DC-DC convertor in the digital system."]
    #[inline(always)]
    pub fn dg_dcdc_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Set this bit to FPU the DC-DC convertor in the digital system."]
    #[inline(always)]
    pub fn dg_dcdc_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Set this bit to enable PD for the DC-DC convertor in the digital system."]
    #[inline(always)]
    pub fn dg_dcdc_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - enable power down ROM in sleep"]
    #[inline(always)]
    pub fn rom0_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - enable power down internal SRAM 0 in sleep"]
    #[inline(always)]
    pub fn inter_ram0_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - enable power down internal SRAM 1 in sleep"]
    #[inline(always)]
    pub fn inter_ram1_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - enable power down internal SRAM 2 in sleep"]
    #[inline(always)]
    pub fn inter_ram2_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - enable power down internal SRAM 3 in sleep"]
    #[inline(always)]
    pub fn inter_ram3_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - enable power down internal SRAM 4 in sleep"]
    #[inline(always)]
    pub fn inter_ram4_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Set this bit to enable PD for the Wi-Fi circuit in sleep."]
    #[inline(always)]
    pub fn wifi_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Set this bit to enable PD for the digital system in sleep."]
    #[inline(always)]
    pub fn dg_wrap_pd_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 3 - Set this bit to FPD the memories in the digital system in sleep."]
    #[inline(always)]
    pub fn lslp_mem_force_pd(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to FPU the memories in the digital system."]
    #[inline(always)]
    pub fn lslp_mem_force_pu(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - ROM force power down"]
    #[inline(always)]
    pub fn rom0_force_pd(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - ROM force power up"]
    #[inline(always)]
    pub fn rom0_force_pu(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - internal SRAM 0 force power down"]
    #[inline(always)]
    pub fn inter_ram0_force_pd(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - internal SRAM 0 force power up"]
    #[inline(always)]
    pub fn inter_ram0_force_pu(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - internal SRAM 1 force power down"]
    #[inline(always)]
    pub fn inter_ram1_force_pd(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - internal SRAM 1 force power up"]
    #[inline(always)]
    pub fn inter_ram1_force_pu(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - internal SRAM 2 force power down"]
    #[inline(always)]
    pub fn inter_ram2_force_pd(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - internal SRAM 2 force power up"]
    #[inline(always)]
    pub fn inter_ram2_force_pu(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - internal SRAM 3 force power down"]
    #[inline(always)]
    pub fn inter_ram3_force_pd(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - internal SRAM 3 force power up"]
    #[inline(always)]
    pub fn inter_ram3_force_pu(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - internal SRAM 4 force power down"]
    #[inline(always)]
    pub fn inter_ram4_force_pd(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - internal SRAM 4 force power up"]
    #[inline(always)]
    pub fn inter_ram4_force_pu(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Set this bit to FPD the Wi-Fi circuit."]
    #[inline(always)]
    pub fn wifi_force_pd(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Set this bit to FPU the Wi-Fi circuit."]
    #[inline(always)]
    pub fn wifi_force_pu(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Set this bit to FPD the digital system."]
    #[inline(always)]
    pub fn dg_wrap_force_pd(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Set this bit to FPD the DC-DC convertor in the digital system."]
    #[inline(always)]
    pub fn dg_wrap_force_pu(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Set this bit to FPD the DC-DC convertor in the digital system."]
    #[inline(always)]
    pub fn dg_dcdc_force_pd(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Set this bit to FPU the DC-DC convertor in the digital system."]
    #[inline(always)]
    pub fn dg_dcdc_force_pu(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Set this bit to enable PD for the DC-DC convertor in the digital system."]
    #[inline(always)]
    pub fn dg_dcdc_pd_en(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - enable power down ROM in sleep"]
    #[inline(always)]
    pub fn rom0_pd_en(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - enable power down internal SRAM 0 in sleep"]
    #[inline(always)]
    pub fn inter_ram0_pd_en(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - enable power down internal SRAM 1 in sleep"]
    #[inline(always)]
    pub fn inter_ram1_pd_en(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - enable power down internal SRAM 2 in sleep"]
    #[inline(always)]
    pub fn inter_ram2_pd_en(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - enable power down internal SRAM 3 in sleep"]
    #[inline(always)]
    pub fn inter_ram3_pd_en(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - enable power down internal SRAM 4 in sleep"]
    #[inline(always)]
    pub fn inter_ram4_pd_en(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set this bit to enable PD for the Wi-Fi circuit in sleep."]
    #[inline(always)]
    pub fn wifi_pd_en(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set this bit to enable PD for the digital system in sleep."]
    #[inline(always)]
    pub fn dg_wrap_pd_en(&mut self) -> crate::BitWriter<'_, DIG_PWC_SPEC> {
        <crate::BitWriter<'_, DIG_PWC_SPEC>>::new(self, 31)
    }
}
#[doc = "`DIG_PWC` register"]
pub struct DIG_PWC_SPEC;
unsafe impl crate::RegisterSpec for DIG_PWC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0055_5550;
}
