#[doc = "Register `DPI_LCD_CTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPI_LCD_CTL` writer"]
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
    #[doc = "Bit 0 - this bit configures dpishutdn signal in dpi interface"]
    #[inline(always)]
    pub fn dpishutdn(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - this bit configures dpicolorm signal in dpi interface"]
    #[inline(always)]
    pub fn dpicolorm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - this bit configures dpiupdatecfg signal in dpi interface"]
    #[inline(always)]
    pub fn dpiupdatecfg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures dpishutdn signal in dpi interface"]
    #[inline(always)]
    pub fn dpishutdn(&mut self) -> crate::BitWriter<'_, DPI_LCD_CTL_SPEC> {
        <crate::BitWriter<'_, DPI_LCD_CTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this bit configures dpicolorm signal in dpi interface"]
    #[inline(always)]
    pub fn dpicolorm(&mut self) -> crate::BitWriter<'_, DPI_LCD_CTL_SPEC> {
        <crate::BitWriter<'_, DPI_LCD_CTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - this bit configures dpiupdatecfg signal in dpi interface"]
    #[inline(always)]
    pub fn dpiupdatecfg(&mut self) -> crate::BitWriter<'_, DPI_LCD_CTL_SPEC> {
        <crate::BitWriter<'_, DPI_LCD_CTL_SPEC>>::new(self, 2)
    }
}
#[doc = "`DPI_LCD_CTL` register"]
pub struct DPI_LCD_CTL_SPEC;
unsafe impl crate::RegisterSpec for DPI_LCD_CTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
