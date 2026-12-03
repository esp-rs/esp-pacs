#[doc = "Register `LCD_LATTER_CMD_VAL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_LATTER_CMD_VAL` writer"]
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
    #[doc = "Bits 0:31 - The LCD write command value of latter cmd cycle."]
    #[inline(always)]
    pub fn lcd_latter_cmd_value(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - The LCD write command value of latter cmd cycle."]
    #[inline(always)]
    pub fn lcd_latter_cmd_value(
        &mut self,
    ) -> crate::FieldWriter<'_, LCD_LATTER_CMD_VAL_SPEC, 32, u32> {
        <crate::FieldWriter<'_, LCD_LATTER_CMD_VAL_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`LCD_LATTER_CMD_VAL` register"]
pub struct LCD_LATTER_CMD_VAL_SPEC;
unsafe impl crate::RegisterSpec for LCD_LATTER_CMD_VAL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
