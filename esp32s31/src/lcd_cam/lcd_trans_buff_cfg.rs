#[doc = "Register `LCD_TRANS_BUFF_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_TRANS_BUFF_CFG` writer"]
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
    #[doc = "Bit 0 - 1:enable lcd trans buffer.0:not enable lcd trans buffer"]
    #[inline(always)]
    pub fn lcd_trans_buffer_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1:enable lcd trans buffer.0:not enable lcd trans buffer"]
    #[inline(always)]
    pub fn lcd_trans_buffer_ena(&mut self) -> crate::BitWriter<'_, LCD_TRANS_BUFF_CFG_SPEC> {
        <crate::BitWriter<'_, LCD_TRANS_BUFF_CFG_SPEC>>::new(self, 0)
    }
}
#[doc = "`LCD_TRANS_BUFF_CFG` register"]
pub struct LCD_TRANS_BUFF_CFG_SPEC;
unsafe impl crate::RegisterSpec for LCD_TRANS_BUFF_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
