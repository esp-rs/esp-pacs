#[doc = "Register `LCD_DATA_DBG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_DATA_DBG` writer"]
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
    #[doc = "Bit 0 - 1:replace the data read from dma.0:not replace the data read from dma"]
    #[inline(always)]
    pub fn lcd_dbg_data_relpace_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:24 - the debug data that used to replace data read from dma"]
    #[inline(always)]
    pub fn lcd_dbg_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 1) & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1:replace the data read from dma.0:not replace the data read from dma"]
    #[inline(always)]
    pub fn lcd_dbg_data_relpace_ena(&mut self) -> crate::BitWriter<'_, LCD_DATA_DBG_SPEC> {
        <crate::BitWriter<'_, LCD_DATA_DBG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:24 - the debug data that used to replace data read from dma"]
    #[inline(always)]
    pub fn lcd_dbg_data(&mut self) -> crate::FieldWriter<'_, LCD_DATA_DBG_SPEC, 24, u32> {
        <crate::FieldWriter<'_, LCD_DATA_DBG_SPEC, 24, u32>>::new(self, 1)
    }
}
#[doc = "`LCD_DATA_DBG` register"]
pub struct LCD_DATA_DBG_SPEC;
unsafe impl crate::RegisterSpec for LCD_DATA_DBG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
