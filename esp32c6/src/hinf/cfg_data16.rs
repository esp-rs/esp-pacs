#[doc = "Register `CFG_DATA16` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CFG_DATA16` writer"]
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
    #[doc = "Bits 0:15 - configure device id of function2 in cis"]
    #[inline(always)]
    pub fn device_id_fn2(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - configure user id of function2 in cis"]
    #[inline(always)]
    pub fn user_id_fn2(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - configure device id of function2 in cis"]
    #[inline(always)]
    pub fn device_id_fn2(&mut self) -> crate::FieldWriter<'_, CFG_DATA16_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CFG_DATA16_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - configure user id of function2 in cis"]
    #[inline(always)]
    pub fn user_id_fn2(&mut self) -> crate::FieldWriter<'_, CFG_DATA16_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CFG_DATA16_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`CFG_DATA16` register"]
pub struct CFG_DATA16_SPEC;
unsafe impl crate::RegisterSpec for CFG_DATA16_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0092_7777;
}
