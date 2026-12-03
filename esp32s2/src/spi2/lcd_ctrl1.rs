#[doc = "Register `LCD_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_CTRL1` writer"]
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
    #[doc = "Bits 0:7 - It is the vertical blank front porch of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_vb_front(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:19 - It is the horizontal active width of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_ha_width(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0x0fff) as u16)
    }
    #[doc = "Bits 20:31 - It is the horizontal total width of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_ht_width(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 20) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - It is the vertical blank front porch of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_vb_front(&mut self) -> crate::FieldWriter<'_, LCD_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, LCD_CTRL1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:19 - It is the horizontal active width of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_ha_width(&mut self) -> crate::FieldWriter<'_, LCD_CTRL1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, LCD_CTRL1_SPEC, 12, u16>>::new(self, 8)
    }
    #[doc = "Bits 20:31 - It is the horizontal total width of a frame. Can be configured in CONF state."]
    #[inline(always)]
    pub fn lcd_ht_width(&mut self) -> crate::FieldWriter<'_, LCD_CTRL1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, LCD_CTRL1_SPEC, 12, u16>>::new(self, 20)
    }
}
#[doc = "`LCD_CTRL1` register"]
pub struct LCD_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for LCD_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
