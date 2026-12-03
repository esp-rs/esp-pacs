#[doc = "Register `DIG_ISO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DIG_ISO` writer"]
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
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn force_off(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Indicates the auto-hold status of the digital GPIOs."]
    #[inline(always)]
    pub fn dg_pad_autohold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 11 - Se this bit to allow the digital GPIOs to enter the autohold status."]
    #[inline(always)]
    pub fn dg_pad_autohold_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to disable the force isolation to the digital GPIOs."]
    #[inline(always)]
    pub fn dg_pad_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to force isolate the digital GPIOs."]
    #[inline(always)]
    pub fn dg_pad_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Set this bit the force unhold the digital GPIOs."]
    #[inline(always)]
    pub fn dg_pad_force_unhold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Set this bit the force hold the digital GPIOs."]
    #[inline(always)]
    pub fn dg_pad_force_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - ROM force ISO"]
    #[inline(always)]
    pub fn rom0_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - ROM force no ISO"]
    #[inline(always)]
    pub fn rom0_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - internal SRAM 0 force ISO"]
    #[inline(always)]
    pub fn inter_ram0_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - internal SRAM 0 force no ISO"]
    #[inline(always)]
    pub fn inter_ram0_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - internal SRAM 1 force ISO"]
    #[inline(always)]
    pub fn inter_ram1_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - internal SRAM 1 force no ISO"]
    #[inline(always)]
    pub fn inter_ram1_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - internal SRAM 2 force ISO"]
    #[inline(always)]
    pub fn inter_ram2_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - internal SRAM 2 force no ISO"]
    #[inline(always)]
    pub fn inter_ram2_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - internal SRAM 3 force ISO"]
    #[inline(always)]
    pub fn inter_ram3_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - internal SRAM 3 force no ISO"]
    #[inline(always)]
    pub fn inter_ram3_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - internal SRAM 4 force ISO"]
    #[inline(always)]
    pub fn inter_ram4_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - internal SRAM 4 force no ISO"]
    #[inline(always)]
    pub fn inter_ram4_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Set this bit to force isolate the Wi-Fi circuits."]
    #[inline(always)]
    pub fn wifi_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Set this bit to disable the force isolation to the Wi-Fi circuits."]
    #[inline(always)]
    pub fn wifi_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Set this bit to force isolate the digital system."]
    #[inline(always)]
    pub fn dg_wrap_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Set this bit to disable the force isolation to the digital system."]
    #[inline(always)]
    pub fn dg_wrap_force_noiso(&self) -> crate::BitReader {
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
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn force_off(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn force_on(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 10 - Se this bit to clear the auto-hold enabler for the digital GPIOs."]
    #[inline(always)]
    pub fn clr_dg_pad_autohold(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Se this bit to allow the digital GPIOs to enter the autohold status."]
    #[inline(always)]
    pub fn dg_pad_autohold_en(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to disable the force isolation to the digital GPIOs."]
    #[inline(always)]
    pub fn dg_pad_force_noiso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to force isolate the digital GPIOs."]
    #[inline(always)]
    pub fn dg_pad_force_iso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Set this bit the force unhold the digital GPIOs."]
    #[inline(always)]
    pub fn dg_pad_force_unhold(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Set this bit the force hold the digital GPIOs."]
    #[inline(always)]
    pub fn dg_pad_force_hold(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - ROM force ISO"]
    #[inline(always)]
    pub fn rom0_force_iso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - ROM force no ISO"]
    #[inline(always)]
    pub fn rom0_force_noiso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - internal SRAM 0 force ISO"]
    #[inline(always)]
    pub fn inter_ram0_force_iso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - internal SRAM 0 force no ISO"]
    #[inline(always)]
    pub fn inter_ram0_force_noiso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - internal SRAM 1 force ISO"]
    #[inline(always)]
    pub fn inter_ram1_force_iso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - internal SRAM 1 force no ISO"]
    #[inline(always)]
    pub fn inter_ram1_force_noiso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - internal SRAM 2 force ISO"]
    #[inline(always)]
    pub fn inter_ram2_force_iso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - internal SRAM 2 force no ISO"]
    #[inline(always)]
    pub fn inter_ram2_force_noiso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - internal SRAM 3 force ISO"]
    #[inline(always)]
    pub fn inter_ram3_force_iso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - internal SRAM 3 force no ISO"]
    #[inline(always)]
    pub fn inter_ram3_force_noiso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - internal SRAM 4 force ISO"]
    #[inline(always)]
    pub fn inter_ram4_force_iso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - internal SRAM 4 force no ISO"]
    #[inline(always)]
    pub fn inter_ram4_force_noiso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Set this bit to force isolate the Wi-Fi circuits."]
    #[inline(always)]
    pub fn wifi_force_iso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set this bit to disable the force isolation to the Wi-Fi circuits."]
    #[inline(always)]
    pub fn wifi_force_noiso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set this bit to force isolate the digital system."]
    #[inline(always)]
    pub fn dg_wrap_force_iso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set this bit to disable the force isolation to the digital system."]
    #[inline(always)]
    pub fn dg_wrap_force_noiso(&mut self) -> crate::BitWriter<'_, DIG_ISO_SPEC> {
        <crate::BitWriter<'_, DIG_ISO_SPEC>>::new(self, 31)
    }
}
#[doc = "`DIG_ISO` register"]
pub struct DIG_ISO_SPEC;
unsafe impl crate::RegisterSpec for DIG_ISO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xaaaa_5000;
}
