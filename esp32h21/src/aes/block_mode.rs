#[doc = "Register `BLOCK_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLOCK_MODE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the block cipher mode of the AES accelerator operating under the DMA-AES working mode. \\\\ 0: ECB (Electronic Code Block)\\\\ 1: CBC (Cipher Block Chaining)\\\\ 2: OFB (Output FeedBack)\\\\ 3: CTR (Counter)\\\\ 4: CFB8 (8-bit Cipher FeedBack)\\\\ 5: CFB128 (128-bit Cipher FeedBack)\\\\ 6: GCM\\\\ 7: Reserved\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BLOCK_MODE {
    #[doc = "0: ECB (Electronic Codebook) mode."]
    Ecb    = 0,
    #[doc = "1: CBC (Cipher Block Chaining) mode."]
    Cbc    = 1,
    #[doc = "2: OFB (Output Feedback) mode."]
    Ofb    = 2,
    #[doc = "3: CTR (Counter) mode."]
    Ctr    = 3,
    #[doc = "4: CFB8 (8-bit Cipher Feedback) mode."]
    Cfb8   = 4,
    #[doc = "5: CFB128 (128-bit Cipher Feedback) mode."]
    Cfb128 = 5,
}
impl From<BLOCK_MODE> for u8 {
    #[inline(always)]
    fn from(variant: BLOCK_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BLOCK_MODE {
    type Ux = u8;
}
impl crate::IsEnum for BLOCK_MODE {}
impl crate::FieldReader<BLOCK_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<BLOCK_MODE> {
        match self.bits {
            0 => Some(BLOCK_MODE::Ecb),
            1 => Some(BLOCK_MODE::Cbc),
            2 => Some(BLOCK_MODE::Ofb),
            3 => Some(BLOCK_MODE::Ctr),
            4 => Some(BLOCK_MODE::Cfb8),
            5 => Some(BLOCK_MODE::Cfb128),
            _ => None,
        }
    }
    #[doc = "ECB (Electronic Codebook) mode."]
    #[inline(always)]
    pub fn is_ecb(&self) -> bool {
        *self == BLOCK_MODE::Ecb
    }
    #[doc = "CBC (Cipher Block Chaining) mode."]
    #[inline(always)]
    pub fn is_cbc(&self) -> bool {
        *self == BLOCK_MODE::Cbc
    }
    #[doc = "OFB (Output Feedback) mode."]
    #[inline(always)]
    pub fn is_ofb(&self) -> bool {
        *self == BLOCK_MODE::Ofb
    }
    #[doc = "CTR (Counter) mode."]
    #[inline(always)]
    pub fn is_ctr(&self) -> bool {
        *self == BLOCK_MODE::Ctr
    }
    #[doc = "CFB8 (8-bit Cipher Feedback) mode."]
    #[inline(always)]
    pub fn is_cfb8(&self) -> bool {
        *self == BLOCK_MODE::Cfb8
    }
    #[doc = "CFB128 (128-bit Cipher Feedback) mode."]
    #[inline(always)]
    pub fn is_cfb128(&self) -> bool {
        *self == BLOCK_MODE::Cfb128
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, BLOCK_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "ECB (Electronic Codebook) mode."]
    #[inline(always)]
    pub fn ecb(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Ecb)
    }
    #[doc = "CBC (Cipher Block Chaining) mode."]
    #[inline(always)]
    pub fn cbc(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Cbc)
    }
    #[doc = "OFB (Output Feedback) mode."]
    #[inline(always)]
    pub fn ofb(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Ofb)
    }
    #[doc = "CTR (Counter) mode."]
    #[inline(always)]
    pub fn ctr(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Ctr)
    }
    #[doc = "CFB8 (8-bit Cipher Feedback) mode."]
    #[inline(always)]
    pub fn cfb8(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Cfb8)
    }
    #[doc = "CFB128 (128-bit Cipher Feedback) mode."]
    #[inline(always)]
    pub fn cfb128(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Cfb128)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Configures the block cipher mode of the AES accelerator operating under the DMA-AES working mode. \\\\ 0: ECB (Electronic Code Block)\\\\ 1: CBC (Cipher Block Chaining)\\\\ 2: OFB (Output FeedBack)\\\\ 3: CTR (Counter)\\\\ 4: CFB8 (8-bit Cipher FeedBack)\\\\ 5: CFB128 (128-bit Cipher FeedBack)\\\\ 6: GCM\\\\ 7: Reserved\\\\"]
    #[inline(always)]
    pub fn block_mode(&self) -> crate::FieldReader<BLOCK_MODE> {
        <crate::FieldReader<BLOCK_MODE>>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the block cipher mode of the AES accelerator operating under the DMA-AES working mode. \\\\ 0: ECB (Electronic Code Block)\\\\ 1: CBC (Cipher Block Chaining)\\\\ 2: OFB (Output FeedBack)\\\\ 3: CTR (Counter)\\\\ 4: CFB8 (8-bit Cipher FeedBack)\\\\ 5: CFB128 (128-bit Cipher FeedBack)\\\\ 6: GCM\\\\ 7: Reserved\\\\"]
    #[inline(always)]
    pub fn block_mode(&mut self) -> crate::FieldWriter<'_, BLOCK_MODE_SPEC, 3, BLOCK_MODE> {
        <crate::FieldWriter<'_, BLOCK_MODE_SPEC, 3, BLOCK_MODE>>::new(self, 0)
    }
}
#[doc = "`BLOCK_MODE` register"]
pub struct BLOCK_MODE_SPEC;
unsafe impl crate::RegisterSpec for BLOCK_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
