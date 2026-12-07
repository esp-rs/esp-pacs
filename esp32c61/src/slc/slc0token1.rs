#[doc = "Register `SLC0TOKEN1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLC0TOKEN1` writer"]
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
    #[doc = "Bits 16:27 - Represents the SLC0 accumulated number of buffers for receiving packets."]
    #[inline(always)]
    pub fn sdio_slc0_token1(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10 - Configures SLC0 token 1 value."]
    #[inline(always)]
    pub fn sdio_slc0_token1_wdata(&mut self) -> crate::FieldWriter<'_, SLC0TOKEN1_SPEC, 11, u16> {
        <crate::FieldWriter<'_, SLC0TOKEN1_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bit 12 - Configures this bit to 1 to write SDIO_SLC0_TOKEN1_WDATA into SDIO_SLC0_TOKEN1."]
    #[inline(always)]
    pub fn sdio_slc0_token1_wr(&mut self) -> crate::BitWriter<'_, SLC0TOKEN1_SPEC> {
        <crate::BitWriter<'_, SLC0TOKEN1_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures this bit to 1 to add 1 to SDIO_SLC0_TOKEN1."]
    #[inline(always)]
    pub fn sdio_slc0_token1_inc(&mut self) -> crate::BitWriter<'_, SLC0TOKEN1_SPEC> {
        <crate::BitWriter<'_, SLC0TOKEN1_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures this bit to 1 to add the value of SDIO_SLC0_TOKEN1_WDATA to SDIO_SLC0_TOKEN1."]
    #[inline(always)]
    pub fn sdio_slc0_token1_inc_more(&mut self) -> crate::BitWriter<'_, SLC0TOKEN1_SPEC> {
        <crate::BitWriter<'_, SLC0TOKEN1_SPEC>>::new(self, 14)
    }
}
#[doc = "`SLC0TOKEN1` register"]
pub struct SLC0TOKEN1_SPEC;
unsafe impl crate::RegisterSpec for SLC0TOKEN1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
