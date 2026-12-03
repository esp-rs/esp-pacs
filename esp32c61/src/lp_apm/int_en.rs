#[doc = "Register `INT_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_EN` writer"]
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
    #[doc = "Configures to enable APM M(0-0) interrupt.\\\\ 0: disable \\\\ 1: enable \\\\"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `M0_APM` field.</div>"]
    #[inline(always)]
    pub fn m_apm(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 1][n as usize];
        <crate::BitReader>::new(((self.bits >> (n * 0)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures to enable APM M(0-0) interrupt.\\\\ 0: disable \\\\ 1: enable \\\\"]
    #[inline(always)]
    pub fn m_apm_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 0, 1, 1)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Configures to enable APM M(0-0) interrupt.\\\\ 0: disable \\\\ 1: enable \\\\"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `M0_APM` field.</div>"]
    #[inline(always)]
    pub fn m_apm(&mut self, n: u8) -> crate::BitWriter<'_, INT_EN_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 1][n as usize];
        <crate::BitWriter<'_, INT_EN_SPEC>>::new(self, n * 0)
    }
}
#[doc = "`INT_EN` register"]
pub struct INT_EN_SPEC;
unsafe impl crate::RegisterSpec for INT_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
