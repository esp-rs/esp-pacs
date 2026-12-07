#[doc = "Register `TOKEN_CON` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - *******Description***********"]
    #[inline(always)]
    pub fn slc0host_token0_dec(&mut self) -> crate::BitWriter<'_, TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, TOKEN_CON_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - *******Description***********"]
    #[inline(always)]
    pub fn slc0host_token1_dec(&mut self) -> crate::BitWriter<'_, TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, TOKEN_CON_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - *******Description***********"]
    #[inline(always)]
    pub fn slc0host_token0_wr(&mut self) -> crate::BitWriter<'_, TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, TOKEN_CON_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - *******Description***********"]
    #[inline(always)]
    pub fn slc0host_token1_wr(&mut self) -> crate::BitWriter<'_, TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, TOKEN_CON_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - *******Description***********"]
    #[inline(always)]
    pub fn slc1host_token0_dec(&mut self) -> crate::BitWriter<'_, TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, TOKEN_CON_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - *******Description***********"]
    #[inline(always)]
    pub fn slc1host_token1_dec(&mut self) -> crate::BitWriter<'_, TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, TOKEN_CON_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - *******Description***********"]
    #[inline(always)]
    pub fn slc1host_token0_wr(&mut self) -> crate::BitWriter<'_, TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, TOKEN_CON_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - *******Description***********"]
    #[inline(always)]
    pub fn slc1host_token1_wr(&mut self) -> crate::BitWriter<'_, TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, TOKEN_CON_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - *******Description***********"]
    #[inline(always)]
    pub fn slc0host_len_wr(&mut self) -> crate::BitWriter<'_, TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, TOKEN_CON_SPEC>>::new(self, 8)
    }
}
#[doc = "`TOKEN_CON` register"]
pub struct TOKEN_CON_SPEC;
unsafe impl crate::RegisterSpec for TOKEN_CON_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
