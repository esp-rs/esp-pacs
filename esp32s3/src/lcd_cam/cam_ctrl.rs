#[doc = "Register `CAM_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CAM_CTRL` writer"]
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
    #[doc = "Bit 0 - Camera stop enable signal, 1: camera stops when GDMA Rx FIFO is full. 0: Do not stop."]
    #[inline(always)]
    pub fn cam_stop_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - Filter threshold value for CAM_VSYNC signal."]
    #[inline(always)]
    pub fn cam_vsync_filter_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bit 4 - 1: Update camera registers. This bit is cleared by hardware. 0: Do not care."]
    #[inline(always)]
    pub fn cam_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - 1: Invert data byte order, only valid in 16-bit mode. 0: Do not change."]
    #[inline(always)]
    pub fn cam_byte_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - 1: Change data bit order, change CAM_DATA_in\\[7:0\\] to CAM_DATA_in\\[0:7\\] in 8-bit mode, and bits\\[15:0\\] to bits\\[0:15\\] in 16-bit mode. 0: Do not change."]
    #[inline(always)]
    pub fn cam_bit_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - 1: Enable to generate LCD_CAM_CAM_HS_INT. 0: Disable."]
    #[inline(always)]
    pub fn cam_line_int_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - 1: Enable CAM_VSYNC to generate in_suc_eof. 0: in_suc_eof is controlled by LCD_CAM_CAM_REC_DATA_BYTELEN."]
    #[inline(always)]
    pub fn cam_vs_eof_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:16 - Integral camera clock divider value."]
    #[inline(always)]
    pub fn cam_clkm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0xff) as u8)
    }
    #[doc = "Bits 17:22 - Fractional clock divider numerator value."]
    #[inline(always)]
    pub fn cam_clkm_div_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x3f) as u8)
    }
    #[doc = "Bits 23:28 - Fractional clock divider denominator value."]
    #[inline(always)]
    pub fn cam_clkm_div_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x3f) as u8)
    }
    #[doc = "Bits 29:30 - Select camera module source clock. 0: Clock source is disabled. 1: XTAL_CLK. 2: PLL_D2_CLK. 3: PLL_F160M_CLK."]
    #[inline(always)]
    pub fn cam_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Camera stop enable signal, 1: camera stops when GDMA Rx FIFO is full. 0: Do not stop."]
    #[inline(always)]
    pub fn cam_stop_en(&mut self) -> crate::BitWriter<'_, CAM_CTRL_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:3 - Filter threshold value for CAM_VSYNC signal."]
    #[inline(always)]
    pub fn cam_vsync_filter_thres(&mut self) -> crate::FieldWriter<'_, CAM_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, CAM_CTRL_SPEC, 3>>::new(self, 1)
    }
    #[doc = "Bit 4 - 1: Update camera registers. This bit is cleared by hardware. 0: Do not care."]
    #[inline(always)]
    pub fn cam_update(&mut self) -> crate::BitWriter<'_, CAM_CTRL_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - 1: Invert data byte order, only valid in 16-bit mode. 0: Do not change."]
    #[inline(always)]
    pub fn cam_byte_order(&mut self) -> crate::BitWriter<'_, CAM_CTRL_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - 1: Change data bit order, change CAM_DATA_in\\[7:0\\] to CAM_DATA_in\\[0:7\\] in 8-bit mode, and bits\\[15:0\\] to bits\\[0:15\\] in 16-bit mode. 0: Do not change."]
    #[inline(always)]
    pub fn cam_bit_order(&mut self) -> crate::BitWriter<'_, CAM_CTRL_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - 1: Enable to generate LCD_CAM_CAM_HS_INT. 0: Disable."]
    #[inline(always)]
    pub fn cam_line_int_en(&mut self) -> crate::BitWriter<'_, CAM_CTRL_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - 1: Enable CAM_VSYNC to generate in_suc_eof. 0: in_suc_eof is controlled by LCD_CAM_CAM_REC_DATA_BYTELEN."]
    #[inline(always)]
    pub fn cam_vs_eof_en(&mut self) -> crate::BitWriter<'_, CAM_CTRL_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:16 - Integral camera clock divider value."]
    #[inline(always)]
    pub fn cam_clkm_div_num(&mut self) -> crate::FieldWriter<'_, CAM_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, CAM_CTRL_SPEC, 8>>::new(self, 9)
    }
    #[doc = "Bits 17:22 - Fractional clock divider numerator value."]
    #[inline(always)]
    pub fn cam_clkm_div_b(&mut self) -> crate::FieldWriter<'_, CAM_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, CAM_CTRL_SPEC, 6>>::new(self, 17)
    }
    #[doc = "Bits 23:28 - Fractional clock divider denominator value."]
    #[inline(always)]
    pub fn cam_clkm_div_a(&mut self) -> crate::FieldWriter<'_, CAM_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, CAM_CTRL_SPEC, 6>>::new(self, 23)
    }
    #[doc = "Bits 29:30 - Select camera module source clock. 0: Clock source is disabled. 1: XTAL_CLK. 2: PLL_D2_CLK. 3: PLL_F160M_CLK."]
    #[inline(always)]
    pub fn cam_clk_sel(&mut self) -> crate::FieldWriter<'_, CAM_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, CAM_CTRL_SPEC, 2>>::new(self, 29)
    }
}
#[doc = "`CAM_CTRL` register"]
pub struct CAM_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CAM_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
