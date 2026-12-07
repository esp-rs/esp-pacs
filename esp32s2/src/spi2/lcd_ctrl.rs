#[doc = "Register `LCD_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_CTRL` writer"]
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
    #[doc = "Bits 0:10 - It is the horizontal blank front porch of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_hb_front(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bits 11:20 - It is the vertical active height of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_va_height(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 11) & 0x03ff) as u16)
    }
    #[doc = "Bits 21:30 - It is the vertical total height of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_vt_height(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 21) & 0x03ff) as u16)
    }
    #[doc = "Bit 31 - 1: Enable LCD mode output vsync, hsync, de. 0: Disable. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_mode_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:10 - It is the horizontal blank front porch of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_hb_front(&mut self) -> crate::FieldWriter<'_, LCD_CTRL_SPEC, 11, u16> {
        <crate::FieldWriter<'_, LCD_CTRL_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bits 11:20 - It is the vertical active height of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_va_height(&mut self) -> crate::FieldWriter<'_, LCD_CTRL_SPEC, 10, u16> {
        <crate::FieldWriter<'_, LCD_CTRL_SPEC, 10, u16>>::new(self, 11)
    }
    #[doc = "Bits 21:30 - It is the vertical total height of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_vt_height(&mut self) -> crate::FieldWriter<'_, LCD_CTRL_SPEC, 10, u16> {
        <crate::FieldWriter<'_, LCD_CTRL_SPEC, 10, u16>>::new(self, 21)
    }
    #[doc = "Bit 31 - 1: Enable LCD mode output vsync, hsync, de. 0: Disable. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_mode_en(&mut self) -> crate::BitWriter<'_, LCD_CTRL_SPEC> {
        <crate::BitWriter<'_, LCD_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`LCD_CTRL` register"]
pub struct LCD_CTRL_SPEC;
unsafe impl crate::RegisterSpec for LCD_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
