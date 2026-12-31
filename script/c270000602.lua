--Zerg Zerglings
--Zerg Zerglings
--scripted by Zedja
local SET_ZERG=0xe06
local COUNTER_EVOLUTION=0xe06
local TOKEN_LARVA=270000699
local CARD_SPAWNING_POOL=270000607
local s,id=GetID()
function s.initial_effect(c)
	c:EnableReviveLimit()
	c:SetSPSummonOnce(id)
	--Fusion Materials: 1 "Larva Token"
	Fusion.AddProcCodeRep(c,TOKEN_LARVA,1,false,false)
	--Must be either Fusion Summoned with the effect of a "Zerg" card, or Special Summoned (from your Extra Deck) by Tributing the above card while you control "Zerg Spawning Pool"
	Fusion.AddContactProc(c,s.contactfil,s.contactop,s.splimit,s.contactcon)
	--If this face-up card would leave the field, return it to the Extra Deck instead
	local e1=Effect.CreateEffect(c)
	e1:SetType(EFFECT_TYPE_SINGLE)
	e1:SetProperty(EFFECT_FLAG_CANNOT_DISABLE)
	e1:SetCode(EFFECT_LEAVE_FIELD_REDIRECT)
	e1:SetCondition(function(e) return e:GetHandler():IsFaceup() and e:GetHandler():GetDestination()~=LOCATION_EXTRA end)
	e1:SetValue(LOCATION_DECKSHF)
	c:RegisterEffect(e1)
	--Return this card to the Extra Deck
	local e2=Effect.CreateEffect(c)
	e2:SetDescription(aux.Stringid(id,1))
	e2:SetCategory(CATEGORY_TOEXTRA)
	e2:SetType(EFFECT_TYPE_QUICK_O)
	e2:SetCode(EVENT_FREE_CHAIN)
	e2:SetRange(LOCATION_MZONE)
	e2:SetCountLimit(1,id)
	e2:SetHintTiming(0,TIMING_MAIN_END|TIMINGS_CHECK_MONSTER_E)
	e2:SetCost(s.burrowcost)
	e2:SetTarget(s.burrowtg)
	e2:SetOperation(s.burrowop)
	c:RegisterEffect(e2)
	--Destroy 1 Spell/Trap your opponent controls, or banish 1 card from your opponent's GY
	local e3=Effect.CreateEffect(c)
	e3:SetDescription(aux.Stringid(id,0))
	e3:SetCategory(CATEGORY_DESTROY+CATEGORY_REMOVE)
	e3:SetType(EFFECT_TYPE_SINGLE+EFFECT_TYPE_TRIGGER_O)
	e3:SetProperty(EFFECT_FLAG_DELAY+EFFECT_FLAG_CARD_TARGET)
	e3:SetCode(EVENT_SPSUMMON_SUCCESS)
	e3:SetTarget(s.target)
	e3:SetOperation(s.operation)
	c:RegisterEffect(e3)
end
s.listed_names={id,TOKEN_LARVA,CARD_SPAWNING_POOL}
s.listed_series={SET_ZERG}
function s.contactfil(tp)
	return Duel.GetReleaseGroup(tp)
end
function s.contactop(g)
	Duel.Release(g,REASON_COST|REASON_MATERIAL)
end
function s.splimit(e,se,sp,st)
	if not se then return false end
	local hc=se:GetHandler()
	--Allow this card's own Contact Fusion procedure, or a Fusion Summon by a Zerg card effect.
	return (se:GetCode()==EFFECT_SPSUMMON_PROC and hc==e:GetHandler())
		or ((st&SUMMON_TYPE_FUSION)==SUMMON_TYPE_FUSION and hc and hc:IsSetCard(SET_ZERG))
end
function s.contactcon(tp)
	return Duel.IsExistingMatchingCard(aux.FaceupFilter(Card.IsCode,CARD_SPAWNING_POOL),tp,LOCATION_ONFIELD,0,1,nil)
end
function s.burrowfilter(c,tp)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsCanRemoveCounter(tp,COUNTER_EVOLUTION,2,REASON_COST)
end
function s.burrowcost(e,tp,eg,ep,ev,re,r,rp,chk)
	if chk==0 then return Duel.IsExistingMatchingCard(s.burrowfilter,tp,LOCATION_ONFIELD,0,1,nil,tp) end
	Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_FACEUP)
	local g=Duel.SelectMatchingCard(tp,s.burrowfilter,tp,LOCATION_ONFIELD,0,1,1,nil,tp)
	Duel.HintSelection(g)
	g:GetFirst():RemoveCounter(tp,COUNTER_EVOLUTION,2,REASON_COST)
end
function s.burrowtg(e,tp,eg,ep,ev,re,r,rp,chk)
	local c=e:GetHandler()
	if chk==0 then return c:IsAbleToExtra() end
	Duel.SetOperationInfo(0,CATEGORY_TOEXTRA,c,1,tp,0)
end
function s.burrowop(e,tp,eg,ep,ev,re,r,rp)
	local c=e:GetHandler()
	if c:IsRelateToEffect(e) then
		Duel.SendtoDeck(c,nil,SEQ_DECKSHUFFLE,REASON_EFFECT)
	end
end
--Highest number of Evolution Counters on a "Zerg Spawning Pool" you control
function s.evolution(tp)
	local g=Duel.GetMatchingGroup(aux.FaceupFilter(Card.IsCode,CARD_SPAWNING_POOL),tp,LOCATION_ONFIELD,0,nil):Filter(aux.NOT(Card.IsDisabled),nil)
	return #g>0 and g:GetMaxGroup(Card.GetCounter,COUNTER_EVOLUTION):GetFirst():GetCounter(COUNTER_EVOLUTION) or 0
end
function s.rmfilter(c)
	return c:IsAbleToRemove()
end
function s.target(e,tp,eg,ep,ev,re,r,rp,chk,chkc)
	if chkc then return false end
	local b1=Duel.IsExistingTarget(Card.IsSpellTrap,tp,0,LOCATION_ONFIELD,1,nil)
	local b2=Duel.IsExistingTarget(s.rmfilter,tp,0,LOCATION_GRAVE,1,nil)
	if chk==0 then return b1 or b2 end
	local evo=s.evolution(tp)
	local ct=evo>=5 and 2 or 1
	local op=Duel.SelectEffect(tp,
		{b1,aux.Stringid(id,2)},
		{b2,aux.Stringid(id,3)},
		{b1 and b2 and evo>=3,aux.Stringid(id,4)})
	local data=e:GetChainData()
	e:SetCategory((op~=2 and CATEGORY_DESTROY or 0)+(op~=1 and CATEGORY_REMOVE or 0))
	if op~=2 then
		Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_DESTROY)
		data.desgroup=Duel.SelectTarget(tp,Card.IsSpellTrap,tp,0,LOCATION_ONFIELD,1,ct,nil)
		Duel.SetOperationInfo(0,CATEGORY_DESTROY,data.desgroup,#data.desgroup,1-tp,0)
	end
	if op~=1 then
		Duel.Hint(HINT_SELECTMSG,tp,HINTMSG_REMOVE)
		data.rmgroup=Duel.SelectTarget(tp,s.rmfilter,tp,0,LOCATION_GRAVE,1,ct,nil)
		Duel.SetOperationInfo(0,CATEGORY_REMOVE,data.rmgroup,#data.rmgroup,1-tp,0)
	end
end
function s.operation(e,tp,eg,ep,ev,re,r,rp)
	local data=e:GetChainData()
	local g1=data.desgroup and data.desgroup:Filter(Card.IsRelateToEffect,nil,e)
	local g2=data.rmgroup and data.rmgroup:Filter(Card.IsRelateToEffect,nil,e)
	local res=g1 and #g1>0 and Duel.Destroy(g1,REASON_EFFECT)>0
	if g2 and #g2>0 then
		if res then Duel.BreakEffect() end
		Duel.Remove(g2,POS_FACEUP,REASON_EFFECT)
	end
end
