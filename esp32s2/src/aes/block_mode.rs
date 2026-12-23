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
#[doc = "Defines the operation type of the AES Accelerator operating under the DMA-AES working mode. For details, see Table 8. & 3'h0(BLOCK_MODE_ECB): ECB # 3'h1(BLOCK_MODE_CBC): CBC # 3'h2(BLOCK_MODE_OFB): OFB # 3'h3(BLOCK_MODE_CTR): CTR # 3'h4(BLOCK_MODE_CFB8): CFB-8 # 3'h5(BLOCK_MODE_CFB128): CFB-128 # 3'h6(BLOCK_MODE_GCM): GCM &\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BLOCK_MODE {
    #[doc = "0: Electronic Codebook (ECB) mode."]
    Ecb    = 0,
    #[doc = "1: Cipher Block Chaining (CBC) mode."]
    Cbc    = 1,
    #[doc = "2: Output Feedback (OFB) mode."]
    Ofb    = 2,
    #[doc = "3: Counter (CTR) mode."]
    Ctr    = 3,
    #[doc = "4: 8-bit Cipher Feedback (CFB8) mode."]
    Cfb8   = 4,
    #[doc = "5: 128-bit Cipher Feedback (CFB128) mode."]
    Cfb128 = 5,
    #[doc = "6: Galois/Counter Mode (GCM)."]
    Gcm    = 6,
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
            6 => Some(BLOCK_MODE::Gcm),
            _ => None,
        }
    }
    #[doc = "Electronic Codebook (ECB) mode."]
    #[inline(always)]
    pub fn is_ecb(&self) -> bool {
        *self == BLOCK_MODE::Ecb
    }
    #[doc = "Cipher Block Chaining (CBC) mode."]
    #[inline(always)]
    pub fn is_cbc(&self) -> bool {
        *self == BLOCK_MODE::Cbc
    }
    #[doc = "Output Feedback (OFB) mode."]
    #[inline(always)]
    pub fn is_ofb(&self) -> bool {
        *self == BLOCK_MODE::Ofb
    }
    #[doc = "Counter (CTR) mode."]
    #[inline(always)]
    pub fn is_ctr(&self) -> bool {
        *self == BLOCK_MODE::Ctr
    }
    #[doc = "8-bit Cipher Feedback (CFB8) mode."]
    #[inline(always)]
    pub fn is_cfb8(&self) -> bool {
        *self == BLOCK_MODE::Cfb8
    }
    #[doc = "128-bit Cipher Feedback (CFB128) mode."]
    #[inline(always)]
    pub fn is_cfb128(&self) -> bool {
        *self == BLOCK_MODE::Cfb128
    }
    #[doc = "Galois/Counter Mode (GCM)."]
    #[inline(always)]
    pub fn is_gcm(&self) -> bool {
        *self == BLOCK_MODE::Gcm
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, BLOCK_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Electronic Codebook (ECB) mode."]
    #[inline(always)]
    pub fn ecb(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Ecb)
    }
    #[doc = "Cipher Block Chaining (CBC) mode."]
    #[inline(always)]
    pub fn cbc(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Cbc)
    }
    #[doc = "Output Feedback (OFB) mode."]
    #[inline(always)]
    pub fn ofb(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Ofb)
    }
    #[doc = "Counter (CTR) mode."]
    #[inline(always)]
    pub fn ctr(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Ctr)
    }
    #[doc = "8-bit Cipher Feedback (CFB8) mode."]
    #[inline(always)]
    pub fn cfb8(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Cfb8)
    }
    #[doc = "128-bit Cipher Feedback (CFB128) mode."]
    #[inline(always)]
    pub fn cfb128(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Cfb128)
    }
    #[doc = "Galois/Counter Mode (GCM)."]
    #[inline(always)]
    pub fn gcm(self) -> &'a mut REG::W {
        self.variant(BLOCK_MODE::Gcm)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Defines the operation type of the AES Accelerator operating under the DMA-AES working mode. For details, see Table 8. & 3'h0(BLOCK_MODE_ECB): ECB # 3'h1(BLOCK_MODE_CBC): CBC # 3'h2(BLOCK_MODE_OFB): OFB # 3'h3(BLOCK_MODE_CTR): CTR # 3'h4(BLOCK_MODE_CFB8): CFB-8 # 3'h5(BLOCK_MODE_CFB128): CFB-128 # 3'h6(BLOCK_MODE_GCM): GCM &"]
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
    #[doc = "Bits 0:2 - Defines the operation type of the AES Accelerator operating under the DMA-AES working mode. For details, see Table 8. & 3'h0(BLOCK_MODE_ECB): ECB # 3'h1(BLOCK_MODE_CBC): CBC # 3'h2(BLOCK_MODE_OFB): OFB # 3'h3(BLOCK_MODE_CTR): CTR # 3'h4(BLOCK_MODE_CFB8): CFB-8 # 3'h5(BLOCK_MODE_CFB128): CFB-128 # 3'h6(BLOCK_MODE_GCM): GCM &"]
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
