#[doc = "Register `DECODER_STATUS5` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DECODER_STATUS5` writer"]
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
    #[doc = "Bits 0:15 - Reserved"]
    #[inline(always)]
    pub fn idct_hfm_data(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:18 - Reserved"]
    #[inline(always)]
    pub fn ns0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:21 - Reserved"]
    #[inline(always)]
    pub fn ns1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bits 22:24 - Reserved"]
    #[inline(always)]
    pub fn ns2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bits 25:27 - Reserved"]
    #[inline(always)]
    pub fn ns3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bit 28 - Reserved"]
    #[inline(always)]
    pub fn data_last_o(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - redundant registers for jpeg"]
    #[inline(always)]
    pub fn rdn_result(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - redundant control registers for jpeg"]
    #[inline(always)]
    pub fn rdn_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 30 - redundant control registers for jpeg"]
    #[inline(always)]
    pub fn rdn_ena(&mut self) -> crate::BitWriter<'_, DECODER_STATUS5_SPEC> {
        <crate::BitWriter<'_, DECODER_STATUS5_SPEC>>::new(self, 30)
    }
}
#[doc = "`DECODER_STATUS5` register"]
pub struct DECODER_STATUS5_SPEC;
unsafe impl crate::RegisterSpec for DECODER_STATUS5_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
