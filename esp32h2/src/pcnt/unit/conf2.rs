#[doc = "Register `CONF2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF2` writer"]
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
    #[doc = "Bits 0:15 - This register is used to configure the thr_h_lim value for unit %s. When pluse_cnt reaches this value, the counter will be cleared to 0."]
    #[inline(always)]
    pub fn cnt_h_lim(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - This register is used to configure the thr_l_lim value for unit %s. When pluse_cnt reaches this value, the counter will be cleared to 0."]
    #[inline(always)]
    pub fn cnt_l_lim(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - This register is used to configure the thr_h_lim value for unit %s. When pluse_cnt reaches this value, the counter will be cleared to 0."]
    #[inline(always)]
    pub fn cnt_h_lim(&mut self) -> crate::FieldWriter<'_, CONF2_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CONF2_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - This register is used to configure the thr_l_lim value for unit %s. When pluse_cnt reaches this value, the counter will be cleared to 0."]
    #[inline(always)]
    pub fn cnt_l_lim(&mut self) -> crate::FieldWriter<'_, CONF2_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CONF2_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`CONF2` register"]
pub struct CONF2_SPEC;
unsafe impl crate::RegisterSpec for CONF2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
