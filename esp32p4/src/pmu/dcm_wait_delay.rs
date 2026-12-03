#[doc = "Register `DCM_WAIT_DELAY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DCM_WAIT_DELAY` writer"]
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
    #[doc = "Bits 0:7 - DCDC pre-on/post off delay"]
    #[inline(always)]
    pub fn dcdc_pre_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - DCDC fb res off delay"]
    #[inline(always)]
    pub fn dcdc_res_off_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:25 - DCDC stable delay"]
    #[inline(always)]
    pub fn dcdc_stable_delay(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - DCDC pre-on/post off delay"]
    #[inline(always)]
    pub fn dcdc_pre_delay(&mut self) -> crate::FieldWriter<'_, DCM_WAIT_DELAY_SPEC, 8> {
        <crate::FieldWriter<'_, DCM_WAIT_DELAY_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - DCDC fb res off delay"]
    #[inline(always)]
    pub fn dcdc_res_off_delay(&mut self) -> crate::FieldWriter<'_, DCM_WAIT_DELAY_SPEC, 8> {
        <crate::FieldWriter<'_, DCM_WAIT_DELAY_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:25 - DCDC stable delay"]
    #[inline(always)]
    pub fn dcdc_stable_delay(&mut self) -> crate::FieldWriter<'_, DCM_WAIT_DELAY_SPEC, 10, u16> {
        <crate::FieldWriter<'_, DCM_WAIT_DELAY_SPEC, 10, u16>>::new(self, 16)
    }
}
#[doc = "`DCM_WAIT_DELAY` register"]
pub struct DCM_WAIT_DELAY_SPEC;
unsafe impl crate::RegisterSpec for DCM_WAIT_DELAY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x004b_0205;
}
