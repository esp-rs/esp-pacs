#[doc = "Register `REGULATOR_DRV_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGULATOR_DRV_CTRL` writer"]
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
    #[doc = "Bits 0:5 - No public"]
    #[inline(always)]
    pub fn regulator_drv_b_monitor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - No public"]
    #[inline(always)]
    pub fn regulator_drv_b_slp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:19 - No public"]
    #[inline(always)]
    pub fn dg_vdd_drv_b_slp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 20:27 - No public"]
    #[inline(always)]
    pub fn dg_vdd_drv_b_monitor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - No public"]
    #[inline(always)]
    pub fn regulator_drv_b_monitor(
        &mut self,
    ) -> crate::FieldWriter<'_, REGULATOR_DRV_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, REGULATOR_DRV_CTRL_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11 - No public"]
    #[inline(always)]
    pub fn regulator_drv_b_slp(&mut self) -> crate::FieldWriter<'_, REGULATOR_DRV_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, REGULATOR_DRV_CTRL_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:19 - No public"]
    #[inline(always)]
    pub fn dg_vdd_drv_b_slp(&mut self) -> crate::FieldWriter<'_, REGULATOR_DRV_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, REGULATOR_DRV_CTRL_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bits 20:27 - No public"]
    #[inline(always)]
    pub fn dg_vdd_drv_b_monitor(&mut self) -> crate::FieldWriter<'_, REGULATOR_DRV_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, REGULATOR_DRV_CTRL_SPEC, 8>>::new(self, 20)
    }
}
#[doc = "`REGULATOR_DRV_CTRL` register"]
pub struct REGULATOR_DRV_CTRL_SPEC;
unsafe impl crate::RegisterSpec for REGULATOR_DRV_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
