#[doc = "Register `CLK_EDGE_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_EDGE_SEL` writer"]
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
    #[doc = "Bits 0:2 - It's used to select the clock phase of the output signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_drv_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - It's used to select the clock phase of the input signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_sam_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - It's used to select the clock phase of the internal signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_slf_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:12 - The high level of the divider clock. The value should be smaller than CCLKIN_EDGE_L."]
    #[inline(always)]
    pub fn ccllkin_edge_h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x0f) as u8)
    }
    #[doc = "Bits 13:16 - The low level of the divider clock. The value should be larger than CCLKIN_EDGE_H."]
    #[inline(always)]
    pub fn ccllkin_edge_l(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x0f) as u8)
    }
    #[doc = "Bits 17:20 - The clock division of cclk_in."]
    #[inline(always)]
    pub fn ccllkin_edge_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x0f) as u8)
    }
    #[doc = "Bit 21 - Enable esdio mode."]
    #[inline(always)]
    pub fn esdio_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Enable esd mode."]
    #[inline(always)]
    pub fn esd_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Sdio clock enable."]
    #[inline(always)]
    pub fn cclk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Enable ultra high speed mode, use dll to generate clk."]
    #[inline(always)]
    pub fn ultra_high_speed_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - It's used to select the clock phase of the output signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_drv_sel(&mut self) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - It's used to select the clock phase of the input signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_sam_sel(&mut self) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:8 - It's used to select the clock phase of the internal signal from phase 0, phase 90, phase 180, phase 270."]
    #[inline(always)]
    pub fn cclkin_edge_slf_sel(&mut self) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 9:12 - The high level of the divider clock. The value should be smaller than CCLKIN_EDGE_L."]
    #[inline(always)]
    pub fn ccllkin_edge_h(&mut self) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4>>::new(self, 9)
    }
    #[doc = "Bits 13:16 - The low level of the divider clock. The value should be larger than CCLKIN_EDGE_H."]
    #[inline(always)]
    pub fn ccllkin_edge_l(&mut self) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4>>::new(self, 13)
    }
    #[doc = "Bits 17:20 - The clock division of cclk_in."]
    #[inline(always)]
    pub fn ccllkin_edge_n(&mut self) -> crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_EDGE_SEL_SPEC, 4>>::new(self, 17)
    }
    #[doc = "Bit 21 - Enable esdio mode."]
    #[inline(always)]
    pub fn esdio_mode(&mut self) -> crate::BitWriter<'_, CLK_EDGE_SEL_SPEC> {
        <crate::BitWriter<'_, CLK_EDGE_SEL_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Enable esd mode."]
    #[inline(always)]
    pub fn esd_mode(&mut self) -> crate::BitWriter<'_, CLK_EDGE_SEL_SPEC> {
        <crate::BitWriter<'_, CLK_EDGE_SEL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Sdio clock enable."]
    #[inline(always)]
    pub fn cclk_en(&mut self) -> crate::BitWriter<'_, CLK_EDGE_SEL_SPEC> {
        <crate::BitWriter<'_, CLK_EDGE_SEL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Enable ultra high speed mode, use dll to generate clk."]
    #[inline(always)]
    pub fn ultra_high_speed_mode(&mut self) -> crate::BitWriter<'_, CLK_EDGE_SEL_SPEC> {
        <crate::BitWriter<'_, CLK_EDGE_SEL_SPEC>>::new(self, 24)
    }
}
#[doc = "`CLK_EDGE_SEL` register"]
pub struct CLK_EDGE_SEL_SPEC;
unsafe impl crate::RegisterSpec for CLK_EDGE_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0082_0200;
}
