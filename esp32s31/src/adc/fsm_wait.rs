#[doc = "Register `FSM_WAIT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FSM_WAIT` writer"]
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
    #[doc = "Bits 0:3 - need_des"]
    #[inline(always)]
    pub fn xpd_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - need_des"]
    #[inline(always)]
    pub fn rstb_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - need_des"]
    #[inline(always)]
    pub fn xpd_wait(&mut self) -> crate::FieldWriter<'_, FSM_WAIT_SPEC, 4> {
        <crate::FieldWriter<'_, FSM_WAIT_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - need_des"]
    #[inline(always)]
    pub fn rstb_wait(&mut self) -> crate::FieldWriter<'_, FSM_WAIT_SPEC, 4> {
        <crate::FieldWriter<'_, FSM_WAIT_SPEC, 4>>::new(self, 4)
    }
}
#[doc = "`FSM_WAIT` register"]
pub struct FSM_WAIT_SPEC;
unsafe impl crate::RegisterSpec for FSM_WAIT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x88;
}
