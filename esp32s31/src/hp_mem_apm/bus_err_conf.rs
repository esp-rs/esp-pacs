#[doc = "Register `BUS_ERR_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BUS_ERR_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether return error response to cpu when access blocked 0: disable error response \\\\ 1: enable error response \\\\"]
    #[inline(always)]
    pub fn bus_err_resp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether return error response to cpu when access blocked 0: disable error response \\\\ 1: enable error response \\\\"]
    #[inline(always)]
    pub fn bus_err_resp_en(&mut self) -> crate::BitWriter<'_, BUS_ERR_CONF_SPEC> {
        <crate::BitWriter<'_, BUS_ERR_CONF_SPEC>>::new(self, 0)
    }
}
#[doc = "`BUS_ERR_CONF` register"]
pub struct BUS_ERR_CONF_SPEC;
unsafe impl crate::RegisterSpec for BUS_ERR_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
