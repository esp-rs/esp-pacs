#[doc = "Register `HOST_SLCHOST_TOKEN_CON` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn host_slc0host_token0_dec(
        &mut self,
    ) -> crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn host_slc0host_token1_dec(
        &mut self,
    ) -> crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn host_slc0host_token0_wr(&mut self) -> crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn host_slc0host_token1_wr(&mut self) -> crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn host_slc1host_token0_dec(
        &mut self,
    ) -> crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn host_slc1host_token1_dec(
        &mut self,
    ) -> crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn host_slc1host_token0_wr(&mut self) -> crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn host_slc1host_token1_wr(&mut self) -> crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn host_slc0host_len_wr(&mut self) -> crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC> {
        <crate::BitWriter<'_, HOST_SLCHOST_TOKEN_CON_SPEC>>::new(self, 8)
    }
}
#[doc = "`HOST_SLCHOST_TOKEN_CON` register"]
pub struct HOST_SLCHOST_TOKEN_CON_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLCHOST_TOKEN_CON_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
