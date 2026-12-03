#[doc = "Register `DEVICE_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEVICE_EN` writer"]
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
    #[doc = "Bits 0:11 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c_device_en(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c_device_en(
        &mut self,
    ) -> crate::FieldWriter<'_, DEVICE_EN_SPEC, 12, u16> {
        <crate::FieldWriter<'_, DEVICE_EN_SPEC, 12, u16>>::new(self, 0)
    }
}
#[doc = "`DEVICE_EN` register"]
pub struct DEVICE_EN_SPEC;
unsafe impl crate::RegisterSpec for DEVICE_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
