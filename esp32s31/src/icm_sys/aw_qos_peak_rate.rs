#[doc = "Register `AW_QOS_PEAK_RATE%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AW_QOS_PEAK_RATE%s` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn reg_aw_qos_peak_rate_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn reg_aw_qos_peak_rate_0(&mut self) -> crate::FieldWriter<'_, AW_QOS_PEAK_RATE_SPEC, 8> {
        <crate::FieldWriter<'_, AW_QOS_PEAK_RATE_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`AW_QOS_PEAK_RATE%s` register"]
pub struct AW_QOS_PEAK_RATE_SPEC;
unsafe impl crate::RegisterSpec for AW_QOS_PEAK_RATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
