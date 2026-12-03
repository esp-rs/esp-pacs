#[doc = "Register `CK8M_TICK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CK8M_TICK_CONF` writer"]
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
    pub fn ck8m_tick_num(&self) -> crate::FieldReader {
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
    pub fn ck8m_tick_num(&mut self) -> crate::FieldWriter<'_, CK8M_TICK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CK8M_TICK_CONF_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`CK8M_TICK_CONF` register"]
pub struct CK8M_TICK_CONF_SPEC;
unsafe impl crate::RegisterSpec for CK8M_TICK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0b;
}
