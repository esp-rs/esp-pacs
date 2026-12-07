#[doc = "Register `SCL_I3C_MST_OD_TIME` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_I3C_MST_OD_TIME` writer"]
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
    #[doc = "Bits 0:15 - SCL Open-Drain low count for I3C transfers targeted to I3C devices."]
    #[inline(always)]
    pub fn reg_i3c_mst_od_low_period(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - SCL Open-Drain High count for I3C transfers targeted to I3C devices."]
    #[inline(always)]
    pub fn reg_i3c_mst_od_high_period(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - SCL Open-Drain low count for I3C transfers targeted to I3C devices."]
    #[inline(always)]
    pub fn reg_i3c_mst_od_low_period(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_I3C_MST_OD_TIME_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SCL_I3C_MST_OD_TIME_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - SCL Open-Drain High count for I3C transfers targeted to I3C devices."]
    #[inline(always)]
    pub fn reg_i3c_mst_od_high_period(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_I3C_MST_OD_TIME_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SCL_I3C_MST_OD_TIME_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`SCL_I3C_MST_OD_TIME` register"]
pub struct SCL_I3C_MST_OD_TIME_SPEC;
unsafe impl crate::RegisterSpec for SCL_I3C_MST_OD_TIME_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0005_0019;
}
