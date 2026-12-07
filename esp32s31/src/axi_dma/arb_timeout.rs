#[doc = "Register `ARB_TIMEOUT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ARB_TIMEOUT` writer"]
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
    #[doc = "Bits 0:15 - This register is used to config tx arbiter time out value"]
    #[inline(always)]
    pub fn tx(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - This register is used to config rx arbiter time out value"]
    #[inline(always)]
    pub fn rx(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - This register is used to config tx arbiter time out value"]
    #[inline(always)]
    pub fn tx(&mut self) -> crate::FieldWriter<'_, ARB_TIMEOUT_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ARB_TIMEOUT_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - This register is used to config rx arbiter time out value"]
    #[inline(always)]
    pub fn rx(&mut self) -> crate::FieldWriter<'_, ARB_TIMEOUT_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ARB_TIMEOUT_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`ARB_TIMEOUT` register"]
pub struct ARB_TIMEOUT_SPEC;
unsafe impl crate::RegisterSpec for ARB_TIMEOUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
