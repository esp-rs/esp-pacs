#[doc = "Register `RF_PWC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RF_PWC` writer"]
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
    #[doc = "Bits 16:31 - need_des"]
    #[inline(always)]
    pub fn xpd_rf_circuit(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 16:31 - need_des"]
    #[inline(always)]
    pub fn xpd_rf_circuit(&mut self) -> crate::FieldWriter<'_, RF_PWC_SPEC, 16, u16> {
        <crate::FieldWriter<'_, RF_PWC_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`RF_PWC` register"]
pub struct RF_PWC_SPEC;
unsafe impl crate::RegisterSpec for RF_PWC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
