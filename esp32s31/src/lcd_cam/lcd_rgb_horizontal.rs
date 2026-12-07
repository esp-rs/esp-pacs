#[doc = "Register `LCD_RGB_HORIZONTAL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_RGB_HORIZONTAL` writer"]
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
    #[doc = "Bits 0:15 - It is the horizontal active width of a frame."]
    #[inline(always)]
    pub fn lcd_ha_width(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - It is the horizontal total width of a frame."]
    #[inline(always)]
    pub fn lcd_ht_width(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - It is the horizontal active width of a frame."]
    #[inline(always)]
    pub fn lcd_ha_width(&mut self) -> crate::FieldWriter<'_, LCD_RGB_HORIZONTAL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, LCD_RGB_HORIZONTAL_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - It is the horizontal total width of a frame."]
    #[inline(always)]
    pub fn lcd_ht_width(&mut self) -> crate::FieldWriter<'_, LCD_RGB_HORIZONTAL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, LCD_RGB_HORIZONTAL_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`LCD_RGB_HORIZONTAL` register"]
pub struct LCD_RGB_HORIZONTAL_SPEC;
unsafe impl crate::RegisterSpec for LCD_RGB_HORIZONTAL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
