#[doc = "Register `_0_LEN_LIM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `_0_LEN_LIM_CONF` writer"]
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
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn slc0_len_lim(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn slc0_len_lim(&mut self) -> crate::FieldWriter<'_, _0_LEN_LIM_CONF_SPEC, 20, u32> {
        <crate::FieldWriter<'_, _0_LEN_LIM_CONF_SPEC, 20, u32>>::new(self, 0)
    }
}
#[doc = "`_0_LEN_LIM_CONF` register"]
pub struct _0_LEN_LIM_CONF_SPEC;
unsafe impl crate::RegisterSpec for _0_LEN_LIM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x5400;
}
