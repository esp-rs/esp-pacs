#[doc = "Register `LCD_MISC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_MISC` writer"]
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
    #[doc = "Bits 1:5 - Set the threshold for Async Tx FIFO full event."]
    #[inline(always)]
    pub fn lcd_afifo_threshold_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x1f) as u8)
    }
    #[doc = "Bits 6:11 - Configure the setup cycles in LCD non-RGB mode. Setup cycles expected = this value + 1."]
    #[inline(always)]
    pub fn lcd_vfk_cyclelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:24 - Configure the hold time cycles in LCD non-RGB mode. Hold cycles expected = this value + 1. %Configure the cycles for vertical back blank region in LCD RGB mode, the cycles = this value + 1. Or configure the hold time cycles in LCD non-RGB mode, the cycles = this value + 1."]
    #[inline(always)]
    pub fn lcd_vbk_cyclelen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x1fff) as u16)
    }
    #[doc = "Bit 25 - 1: Send the next frame data when the current frame is sent out. 0: LCD stops when the current frame is sent out."]
    #[inline(always)]
    pub fn lcd_next_frame_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - 1: Enable blank region when LCD sends data out. 0: No blank region."]
    #[inline(always)]
    pub fn lcd_bk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28 - 1: LCD_CD = !LCD_CAM_LCD_CD_IDLE_EDGE when LCD is in DOUT phase. 0: LCD_CD = LCD_CAM_LCD_CD_IDLE_EDGE."]
    #[inline(always)]
    pub fn lcd_cd_data_set(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - 1: LCD_CD = !LCD_CAM_LCD_CD_IDLE_EDGE when LCD is in DUMMY phase. 0: LCD_CD = LCD_CAM_LCD_CD_IDLE_EDGE."]
    #[inline(always)]
    pub fn lcd_cd_dummy_set(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - 1: LCD_CD = !LCD_CAM_LCD_CD_IDLE_EDGE when LCD is in CMD phase. 0: LCD_CD = LCD_CAM_LCD_CD_IDLE_EDGE."]
    #[inline(always)]
    pub fn lcd_cd_cmd_set(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - The default value of LCD_CD."]
    #[inline(always)]
    pub fn lcd_cd_idle_edge(&self) -> crate::BitReader {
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
    #[doc = "Bits 1:5 - Set the threshold for Async Tx FIFO full event."]
    #[inline(always)]
    pub fn lcd_afifo_threshold_num(&mut self) -> crate::FieldWriter<'_, LCD_MISC_SPEC, 5> {
        <crate::FieldWriter<'_, LCD_MISC_SPEC, 5>>::new(self, 1)
    }
    #[doc = "Bits 6:11 - Configure the setup cycles in LCD non-RGB mode. Setup cycles expected = this value + 1."]
    #[inline(always)]
    pub fn lcd_vfk_cyclelen(&mut self) -> crate::FieldWriter<'_, LCD_MISC_SPEC, 6> {
        <crate::FieldWriter<'_, LCD_MISC_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:24 - Configure the hold time cycles in LCD non-RGB mode. Hold cycles expected = this value + 1. %Configure the cycles for vertical back blank region in LCD RGB mode, the cycles = this value + 1. Or configure the hold time cycles in LCD non-RGB mode, the cycles = this value + 1."]
    #[inline(always)]
    pub fn lcd_vbk_cyclelen(&mut self) -> crate::FieldWriter<'_, LCD_MISC_SPEC, 13, u16> {
        <crate::FieldWriter<'_, LCD_MISC_SPEC, 13, u16>>::new(self, 12)
    }
    #[doc = "Bit 25 - 1: Send the next frame data when the current frame is sent out. 0: LCD stops when the current frame is sent out."]
    #[inline(always)]
    pub fn lcd_next_frame_en(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - 1: Enable blank region when LCD sends data out. 0: No blank region."]
    #[inline(always)]
    pub fn lcd_bk_en(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Async Tx FIFO reset signal."]
    #[inline(always)]
    pub fn lcd_afifo_reset(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - 1: LCD_CD = !LCD_CAM_LCD_CD_IDLE_EDGE when LCD is in DOUT phase. 0: LCD_CD = LCD_CAM_LCD_CD_IDLE_EDGE."]
    #[inline(always)]
    pub fn lcd_cd_data_set(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - 1: LCD_CD = !LCD_CAM_LCD_CD_IDLE_EDGE when LCD is in DUMMY phase. 0: LCD_CD = LCD_CAM_LCD_CD_IDLE_EDGE."]
    #[inline(always)]
    pub fn lcd_cd_dummy_set(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - 1: LCD_CD = !LCD_CAM_LCD_CD_IDLE_EDGE when LCD is in CMD phase. 0: LCD_CD = LCD_CAM_LCD_CD_IDLE_EDGE."]
    #[inline(always)]
    pub fn lcd_cd_cmd_set(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - The default value of LCD_CD."]
    #[inline(always)]
    pub fn lcd_cd_idle_edge(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 31)
    }
}
#[doc = "`LCD_MISC` register"]
pub struct LCD_MISC_SPEC;
unsafe impl crate::RegisterSpec for LCD_MISC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x22;
}
