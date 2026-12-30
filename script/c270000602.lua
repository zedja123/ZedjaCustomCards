--Zerg Zerglings
--Zerg Zerglings
--scripted by Zedja
local COUNTER_EVOLUTION=0xe06
local TOKEN_LARVA=270000699
local CARD_SPAWNING_POOL=270000607
local CARD_NYDUS_NETWORK=270000611
local s,id=GetID()
function s.initial_effect(c)
	c:EnableReviveLimit()
	c:SetSPSummonOnce(id)
	--Fusion Materials: 1 "Larva Token"
	Fusion.AddProcCodeRep(c,TOKEN_LARVA,1,true,true)
	--Must be either Fusion Summoned with "Zerg Nydus Network", or Special Summoned (from your Extra Deck) by Tributing the above card while you control "Zerg Spawning Pool"
	Fusion.AddContactProc(c,s.contactfil,s.contactop,s.splimit,s.contactcon)
	--If this face-up card would leave the field, return it to the Extra Deck instead
	local e1=Effect.CreateEffect(c)
	e1:SetType(EFFECT_TYPE_SINGLE)
	e1:SetProperty(EFFECT_FLAG_CANNOT_DISABLE)
	e1:SetCode(EFFECT_LEAVE_FIELD_REDIRECT)
	e1:SetCondition(function(e) return e:GetHandler():IsFaceup() and e:GetHandler():GetDestination()~=LOCATION_EXTRA end)
	e1:SetValue(LOCATION_DECKSHF)
	c:RegisterEffect(e1)
	--Destroy 1 Spell/Trap your opponent controls (or up to 2)
	local e2=Effect.CreateEffect(c)
	e2:SetDescription(aux.Stringid(id,0))
	e2:SetCategory(CATEGORY_DESTROY)
	e2:SetType(EFFECT_TYPE_SINGLE+EFFECT_TYPE_TRIGGER_O)
	e2:SetProperty(EFFECT_FLAG_DELAY+EFFECT_FLAG_CARD_TARGET)
	e2:SetCode(EVENT_SPSUMMON_SUCCESS)
	e2:SetTarget(s.target)
	e2:SetOperation(s.operation)
	c:RegisterEffect(e2)
end
s.listed_names={id,TOKEN_LARVA,CARD_SPAWNING_POOL,CARD_NYDUS_NETWORK}
function s.contactfil(tp)
	return Duel.GetReleaseGroup(tp)
end
function s.contactop(g)
	Duel.Release(g,REASON_COST|REASON_MATERIAL)
end
function s.splimit(e,se,sp,st)
	return (st&SUMMON_TYPE_FUSION)==SUMMON_TYPE_FUSION and se and se:GetHandler():IsCode(CARD_NYDUS_NETWORK)
end
function s.contactcon(tp)
	return Duel.IsExistingMatchingCard(aux.FaceupFilter(Card.IsCode,CARD_SPAWNING_POOL),tp,LOCATION_ONFIELD,0,1,nil)
end
function s.evolvedfilter(c)
	return c:IsFaceup() and c:IsCode(CARD_SPAWNING_POOL) and c:GetCounter(COUNTER_EVOLUTION)==2
end
function s.target(e,tp,eg,ep,ev,re,r,rp,chk,chkc)
	if chkc then return chkc:IsControler(1-tp) and chkc:IsLocation(LOCATION_ONFIELD) and chkc:IsSpellTrap() end
	if chk==0 then return Duel.IsExistingTarget(Card.IsSpellTrap,tp,0,LOCATION_ONFIELD,1,nil) end
	local ct=Duel.IsExistingMatchingCard(s.evolvedfilter,tp,LOCATION_ONFIELD,0,1,nil) and 2 or 1
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_DESTROY)
	local g=Duel.SelectTarget(tp,Card.IsSpellTrap,tp,0,LOCATION_ONFIELD,1,ct,nil)
	Duel.SetOperationInfo(0,CATEGORY_DESTROY,g,#g,1-tp,0)
end
function s.operation(e,tp,eg,ep,ev,re,r,rp)
	local g=Duel.GetTargetCards(e)
	if #g>0 then
		Duel.Destroy(g,REASON_EFFECT)
	end
end
