#[doc = "Register `LCD_DLY_MODE_CFG2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_DLY_MODE_CFG2` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "The output data bit %s is delayed by module clock LCD_CLK"]
pub use super::lcd_dly_mode_cfg1::DELAY_MODE;
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "The output data bit (0-15) is delayed by module clock LCD_CLK"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DOUT0_MODE` field.</div>"]
    #[inline(always)]
    pub fn dout_mode(&self, n: u8) -> crate::FieldReader<DELAY_MODE> {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        <crate::FieldReader<DELAY_MODE>>::new(((self.bits >> (n * 2)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "The output data bit (0-15) is delayed by module clock LCD_CLK"]
    #[inline(always)]
    pub fn dout_mode_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader<DELAY_MODE>> {
        crate::FieldArrayIter::new(self.bits, 0, 2, 3, 16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "The output data bit (0-15) is delayed by module clock LCD_CLK"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DOUT0_MODE` field.</div>"]
    #[inline(always)]
    pub fn dout_mode(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, LCD_DLY_MODE_CFG2_SPEC, 2, DELAY_MODE> {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        <crate::FieldWriter<'_, LCD_DLY_MODE_CFG2_SPEC, 2, DELAY_MODE>>::new(self, n * 2)
    }
}
#[doc = "`LCD_DLY_MODE_CFG2` register"]
pub struct LCD_DLY_MODE_CFG2_SPEC;
unsafe impl crate::RegisterSpec for LCD_DLY_MODE_CFG2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
