#[doc = "Register `AR_QOS_ID_FILTER%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AR_QOS_ID_FILTER%s` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn reg_ar_qos_id_filter_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn reg_ar_qos_id_filter_0(&mut self) -> crate::FieldWriter<'_, AR_QOS_ID_FILTER_SPEC, 4> {
        <crate::FieldWriter<'_, AR_QOS_ID_FILTER_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`AR_QOS_ID_FILTER%s` register"]
pub struct AR_QOS_ID_FILTER_SPEC;
unsafe impl crate::RegisterSpec for AR_QOS_ID_FILTER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f;
}
