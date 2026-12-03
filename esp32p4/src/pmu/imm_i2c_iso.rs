#[doc = "Register `IMM_I2C_ISO` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn tie_high_i2c_iso_en(&mut self) -> crate::BitWriter<'_, IMM_I2C_ISO_SPEC> {
        <crate::BitWriter<'_, IMM_I2C_ISO_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn tie_low_i2c_iso_en(&mut self) -> crate::BitWriter<'_, IMM_I2C_ISO_SPEC> {
        <crate::BitWriter<'_, IMM_I2C_ISO_SPEC>>::new(self, 31)
    }
}
#[doc = "`IMM_I2C_ISO` register"]
pub struct IMM_I2C_ISO_SPEC;
unsafe impl crate::RegisterSpec for IMM_I2C_ISO_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
