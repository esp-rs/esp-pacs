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
    #[doc = "Bits 0:7 - the cycle which saradc controller in xpd state"]
    #[inline(always)]
    pub fn xpd_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - the cycle which saradc controller in rst state"]
    #[inline(always)]
    pub fn rstb_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - the cycle which saradc controller in standby state"]
    #[inline(always)]
    pub fn standby_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - the cycle which saradc controller in xpd state"]
    #[inline(always)]
    pub fn xpd_wait(&mut self) -> crate::FieldWriter<'_, FSM_WAIT_SPEC, 8> {
        <crate::FieldWriter<'_, FSM_WAIT_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - the cycle which saradc controller in rst state"]
    #[inline(always)]
    pub fn rstb_wait(&mut self) -> crate::FieldWriter<'_, FSM_WAIT_SPEC, 8> {
        <crate::FieldWriter<'_, FSM_WAIT_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - the cycle which saradc controller in standby state"]
    #[inline(always)]
    pub fn standby_wait(&mut self) -> crate::FieldWriter<'_, FSM_WAIT_SPEC, 8> {
        <crate::FieldWriter<'_, FSM_WAIT_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`FSM_WAIT` register"]
pub struct FSM_WAIT_SPEC;
unsafe impl crate::RegisterSpec for FSM_WAIT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00ff_0808;
}
