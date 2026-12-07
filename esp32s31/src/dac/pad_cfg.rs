#[doc = "Register `PAD_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_CFG` writer"]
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
    #[doc = "Bit 0 - 1 to let DAC PAD 0 enter High speed mode"]
    #[inline(always)]
    pub fn hs_mode_pad_0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1 to power on DAC PAD 0"]
    #[inline(always)]
    pub fn xpd_pad_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - 1 to enable adc mux for DAC PAD 0"]
    #[inline(always)]
    pub fn en_adc_mux_pad_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - 1 to start sample and hold mode for DAC PAD 0"]
    #[inline(always)]
    pub fn dsamp_ls_pad_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1 to Calibrate the buffer of DAC PAD 0 (DBUF of pad 1 must be 1 during this operation)"]
    #[inline(always)]
    pub fn dcal_ls_pad_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - 1 to turn on the buffer of DAC PAD 0"]
    #[inline(always)]
    pub fn dbuf_ls_pad_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - 1 to turn on the DAC PAD 0 during sample and hold mode"]
    #[inline(always)]
    pub fn on_ls_pad_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - 1 to let DAC PAD 1 enter High speed mode"]
    #[inline(always)]
    pub fn hs_mode_pad_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - 1 to power on DAC PAD 1"]
    #[inline(always)]
    pub fn xpd_pad_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - 1 to enable adc mux for DAC PAD 1"]
    #[inline(always)]
    pub fn en_adc_mux_pad_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - 1 to start sample and hold mode for DAC PAD 1"]
    #[inline(always)]
    pub fn dsamp_ls_pad_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - 1 to Calibrate the buffer of DAC PAD 1 (DBUF of pad 1 must be 1 during this operation)"]
    #[inline(always)]
    pub fn dcal_ls_pad_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - 1 to turn on the buffer of DAC PAD 1"]
    #[inline(always)]
    pub fn dbuf_ls_pad_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - 1 to turn on the DAC PAD 1 during sample and hold mode"]
    #[inline(always)]
    pub fn on_ls_pad_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:29 - divide number between clk ls and clk hs"]
    #[inline(always)]
    pub fn div_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0xffff) as u16)
    }
    #[doc = "Bit 30 - 1:when buffer is activated, allow using full code of maximum bitwidth 0:when buffer is not activated, should always be 0"]
    #[inline(always)]
    pub fn dbuf_range_ls_pad_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 1:when buffer is activated, allow using full code of maximum bitwidth 0:when buffer is not activated, should always be 0"]
    #[inline(always)]
    pub fn dbuf_range_ls_pad_1(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - 1 to let DAC PAD 0 enter High speed mode"]
    #[inline(always)]
    pub fn hs_mode_pad_0(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1 to power on DAC PAD 0"]
    #[inline(always)]
    pub fn xpd_pad_0(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - 1 to enable adc mux for DAC PAD 0"]
    #[inline(always)]
    pub fn en_adc_mux_pad_0(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - 1 to start sample and hold mode for DAC PAD 0"]
    #[inline(always)]
    pub fn dsamp_ls_pad_0(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - 1 to Calibrate the buffer of DAC PAD 0 (DBUF of pad 1 must be 1 during this operation)"]
    #[inline(always)]
    pub fn dcal_ls_pad_0(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - 1 to turn on the buffer of DAC PAD 0"]
    #[inline(always)]
    pub fn dbuf_ls_pad_0(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - 1 to turn on the DAC PAD 0 during sample and hold mode"]
    #[inline(always)]
    pub fn on_ls_pad_0(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - 1 to let DAC PAD 1 enter High speed mode"]
    #[inline(always)]
    pub fn hs_mode_pad_1(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - 1 to power on DAC PAD 1"]
    #[inline(always)]
    pub fn xpd_pad_1(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - 1 to enable adc mux for DAC PAD 1"]
    #[inline(always)]
    pub fn en_adc_mux_pad_1(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - 1 to start sample and hold mode for DAC PAD 1"]
    #[inline(always)]
    pub fn dsamp_ls_pad_1(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - 1 to Calibrate the buffer of DAC PAD 1 (DBUF of pad 1 must be 1 during this operation)"]
    #[inline(always)]
    pub fn dcal_ls_pad_1(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - 1 to turn on the buffer of DAC PAD 1"]
    #[inline(always)]
    pub fn dbuf_ls_pad_1(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - 1 to turn on the DAC PAD 1 during sample and hold mode"]
    #[inline(always)]
    pub fn on_ls_pad_1(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:29 - divide number between clk ls and clk hs"]
    #[inline(always)]
    pub fn div_num(&mut self) -> crate::FieldWriter<'_, PAD_CFG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, PAD_CFG_SPEC, 16, u16>>::new(self, 14)
    }
    #[doc = "Bit 30 - 1:when buffer is activated, allow using full code of maximum bitwidth 0:when buffer is not activated, should always be 0"]
    #[inline(always)]
    pub fn dbuf_range_ls_pad_0(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 1:when buffer is activated, allow using full code of maximum bitwidth 0:when buffer is not activated, should always be 0"]
    #[inline(always)]
    pub fn dbuf_range_ls_pad_1(&mut self) -> crate::BitWriter<'_, PAD_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`PAD_CFG` register"]
pub struct PAD_CFG_SPEC;
unsafe impl crate::RegisterSpec for PAD_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000;
}
