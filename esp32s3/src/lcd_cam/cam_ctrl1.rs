#[doc = "Register `CAM_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CAM_CTRL1` writer"]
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
    #[doc = "Bits 0:15 - Configure camera received data byte length. When the length of received data reaches this value + 1, GDMA in_suc_eof_int is triggered."]
    #[inline(always)]
    pub fn cam_rec_data_bytelen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:21 - Configure line number. When the number of received lines reaches this value + 1, LCD_CAM_CAM_HS_INT is triggered."]
    #[inline(always)]
    pub fn cam_line_int_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bit 22 - 1: Invert the input signal CAM_PCLK. 0: Do not invert."]
    #[inline(always)]
    pub fn cam_clk_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - 1: Enable CAM_VSYNC filter function. 0: Bypass."]
    #[inline(always)]
    pub fn cam_vsync_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - 1: The width of input data is 16 bits. 0: The width of input data is 8 bits."]
    #[inline(always)]
    pub fn cam_2byte_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - CAM_DE invert enable signal, valid in high level."]
    #[inline(always)]
    pub fn cam_de_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - CAM_HSYNC invert enable signal, valid in high level."]
    #[inline(always)]
    pub fn cam_hsync_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - CAM_VSYNC invert enable signal, valid in high level."]
    #[inline(always)]
    pub fn cam_vsync_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - 1: Input control signals are CAM_DE and CAM_HSYNC. CAM_VSYNC is 1. 0: Input control signals are CAM_DE and CAM_VSYNC. CAM_HSYNC and CAM_DE are all 1 at the the same time."]
    #[inline(always)]
    pub fn cam_vh_de_mode_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Camera module start signal."]
    #[inline(always)]
    pub fn cam_start(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:15 - Configure camera received data byte length. When the length of received data reaches this value + 1, GDMA in_suc_eof_int is triggered."]
    #[inline(always)]
    pub fn cam_rec_data_bytelen(&mut self) -> crate::FieldWriter<'_, CAM_CTRL1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CAM_CTRL1_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:21 - Configure line number. When the number of received lines reaches this value + 1, LCD_CAM_CAM_HS_INT is triggered."]
    #[inline(always)]
    pub fn cam_line_int_num(&mut self) -> crate::FieldWriter<'_, CAM_CTRL1_SPEC, 6> {
        <crate::FieldWriter<'_, CAM_CTRL1_SPEC, 6>>::new(self, 16)
    }
    #[doc = "Bit 22 - 1: Invert the input signal CAM_PCLK. 0: Do not invert."]
    #[inline(always)]
    pub fn cam_clk_inv(&mut self) -> crate::BitWriter<'_, CAM_CTRL1_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL1_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - 1: Enable CAM_VSYNC filter function. 0: Bypass."]
    #[inline(always)]
    pub fn cam_vsync_filter_en(&mut self) -> crate::BitWriter<'_, CAM_CTRL1_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL1_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - 1: The width of input data is 16 bits. 0: The width of input data is 8 bits."]
    #[inline(always)]
    pub fn cam_2byte_en(&mut self) -> crate::BitWriter<'_, CAM_CTRL1_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL1_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - CAM_DE invert enable signal, valid in high level."]
    #[inline(always)]
    pub fn cam_de_inv(&mut self) -> crate::BitWriter<'_, CAM_CTRL1_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - CAM_HSYNC invert enable signal, valid in high level."]
    #[inline(always)]
    pub fn cam_hsync_inv(&mut self) -> crate::BitWriter<'_, CAM_CTRL1_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL1_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - CAM_VSYNC invert enable signal, valid in high level."]
    #[inline(always)]
    pub fn cam_vsync_inv(&mut self) -> crate::BitWriter<'_, CAM_CTRL1_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL1_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - 1: Input control signals are CAM_DE and CAM_HSYNC. CAM_VSYNC is 1. 0: Input control signals are CAM_DE and CAM_VSYNC. CAM_HSYNC and CAM_DE are all 1 at the the same time."]
    #[inline(always)]
    pub fn cam_vh_de_mode_en(&mut self) -> crate::BitWriter<'_, CAM_CTRL1_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL1_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Camera module start signal."]
    #[inline(always)]
    pub fn cam_start(&mut self) -> crate::BitWriter<'_, CAM_CTRL1_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL1_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Camera module reset signal."]
    #[inline(always)]
    pub fn cam_reset(&mut self) -> crate::BitWriter<'_, CAM_CTRL1_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL1_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Camera Async Rx FIFO reset signal."]
    #[inline(always)]
    pub fn cam_afifo_reset(&mut self) -> crate::BitWriter<'_, CAM_CTRL1_SPEC> {
        <crate::BitWriter<'_, CAM_CTRL1_SPEC>>::new(self, 31)
    }
}
#[doc = "`CAM_CTRL1` register"]
pub struct CAM_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for CAM_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
